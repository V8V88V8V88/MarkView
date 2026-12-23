use std::cell::{Cell, OnceCell, RefCell};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};

use adw::prelude::*;
use gtk4::{gdk, gio, glib, graphene, Orientation};

struct Node {
    path: PathBuf,
    children: Option<gio::ListStore>,
}

#[derive(Default)]
struct Folder {
    folders: BTreeMap<(String, PathBuf), Folder>,
    files: Vec<PathBuf>,
}

impl Folder {
    fn insert(&mut self, file: &Path) {
        let mut folder = self;
        let ancestors: Vec<&Path> = file.ancestors().skip(1).filter(|p| !p.as_os_str().is_empty()).collect();
        for path in ancestors.into_iter().rev() {
            folder = folder.folders.entry((file_name(path).to_lowercase(), path.to_path_buf())).or_default();
        }
        folder.files.push(file.to_path_buf());
    }

    fn into_store(self) -> gio::ListStore {
        let folders = self
            .folders
            .into_iter()
            .map(|((_, path), folder)| Node { path, children: Some(folder.into_store()) });
        let files = self.files.into_iter().map(|path| Node { path, children: None });
        folders.chain(files).map(glib::BoxedAnyObject::new).collect()
    }
}

fn file_name(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn path_of(row: &gtk4::TreeListRow) -> Option<PathBuf> {
    let item = row.item().and_downcast::<glib::BoxedAnyObject>()?;
    let path = item.borrow::<Node>().path.clone();
    Some(path)
}

fn children_of(object: &glib::Object) -> Option<gio::ListStore> {
    let item = object.downcast_ref::<glib::BoxedAnyObject>()?;
    let children = item.borrow::<Node>().children.clone();
    children
}

fn index_in(store: &gio::ListStore, path: &Path) -> Option<u32> {
    (0..store.n_items()).find(|&i| {
        store
            .item(i)
            .and_downcast::<glib::BoxedAnyObject>()
            .is_some_and(|item| item.borrow::<Node>().path == path)
    })
}

pub struct FolderTree {
    widget: gtk4::PopoverBin,
    stack: gtk4::Stack,
    empty: adw::StatusPage,
    list: gtk4::ListView,
    menu: gtk4::PopoverMenu,
    store: gio::ListStore,
    tree: gtk4::TreeListModel,
    selection: gtk4::SingleSelection,
    folder: RefCell<PathBuf>,
    files: RefCell<Vec<PathBuf>>,
    expanded: RefCell<Vec<PathBuf>>,
    query: RefCell<String>,
    current: RefCell<Option<PathBuf>>,
    sync_pending: Cell<bool>,
    menu_target: RefCell<Option<PathBuf>>,
    on_open: OnceCell<Box<dyn Fn(gio::File)>>,
}

impl FolderTree {
    pub fn new(menu_model: &gio::Menu) -> Rc<Self> {
        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let tree = gtk4::TreeListModel::new(store.clone(), false, false, |item| {
            children_of(item).map(|children| children.upcast())
        });
        let selection = gtk4::SingleSelection::builder()
            .model(&tree)
            .autoselect(false)
            .can_unselect(true)
            .build();
        let factory = gtk4::SignalListItemFactory::new();
        let list = gtk4::ListView::builder()
            .model(&selection)
            .factory(&factory)
            .tab_behavior(gtk4::ListTabBehavior::Item)
            .css_classes(["navigation-sidebar"])
            .build();
        let scroll = gtk4::ScrolledWindow::builder()
            .child(&list)
            .hscrollbar_policy(gtk4::PolicyType::Never)
            .vexpand(true)
            .build();
        let empty = adw::StatusPage::builder().css_classes(["compact"]).build();
        let stack = gtk4::Stack::new();
        stack.add_named(&scroll, Some("files"));
        stack.add_named(&empty, Some("empty"));
        let menu = gtk4::PopoverMenu::builder()
            .menu_model(menu_model)
            .has_arrow(false)
            .halign(gtk4::Align::Start)
            .build();
        let widget = gtk4::PopoverBin::new();
        widget.set_child(Some(&stack));
        widget.set_popover(Some(&menu));

        let this = Rc::new(Self {
            widget,
            stack,
            empty,
            list,
            menu,
            store,
            tree,
            selection,
            folder: RefCell::default(),
            files: RefCell::default(),
            expanded: RefCell::default(),
            query: RefCell::default(),
            current: RefCell::default(),
            sync_pending: Cell::new(false),
            menu_target: RefCell::default(),
            on_open: OnceCell::new(),
        });
        this.setup_rows(&factory);
        this.setup_signals();
        this.setup_keys();
        this
    }

    pub fn widget(&self) -> &gtk4::PopoverBin {
        &self.widget
    }

    pub fn connect_open(&self, f: impl Fn(gio::File) + 'static) {
        let _ = self.on_open.set(Box::new(f));
    }

    fn setup_rows(self: &Rc<Self>, factory: &gtk4::SignalListItemFactory) {
        let weak = Rc::downgrade(self);
        factory.connect_setup(move |_, item| {
            let Some(item) = item.downcast_ref::<gtk4::ListItem>() else { return };
            item.set_focusable(false);
            let label = gtk4::Label::builder()
                .xalign(0.0)
                .hexpand(true)
                .ellipsize(gtk4::pango::EllipsizeMode::Middle)
                .build();
            let content = gtk4::Box::new(Orientation::Horizontal, 8);
            content.append(&gtk4::Image::new());
            content.append(&label);
            let expander = gtk4::TreeExpander::builder().child(&content).build();
            Self::setup_clicks(&weak, item, &expander);
            item.set_child(Some(&expander));
        });
        factory.connect_bind(|_, item| {
            let Some(item) = item.downcast_ref::<gtk4::ListItem>() else { return };
            let Some(expander) = item.child().and_downcast::<gtk4::TreeExpander>() else { return };
            let Some(row) = item.item().and_downcast::<gtk4::TreeListRow>() else { return };
            let Some(path) = path_of(&row) else { return };
            expander.set_list_row(Some(&row));
            expander.set_tooltip_text(path.to_str());
            let icon = expander.child().and_then(|c| c.first_child()).and_downcast::<gtk4::Image>();
            let label = expander.child().and_then(|c| c.last_child()).and_downcast::<gtk4::Label>();
            if let (Some(icon), Some(label)) = (icon, label) {
                let folder = row.is_expandable();
                icon.set_icon_name(Some(if folder { "folder-symbolic" } else { "text-x-generic-symbolic" }));
                label.set_label(&file_name(&path));
            }
        });
        factory.connect_unbind(|_, item| {
            let expander = item
                .downcast_ref::<gtk4::ListItem>()
                .and_then(|item| item.child())
                .and_downcast::<gtk4::TreeExpander>();
            if let Some(expander) = expander {
                expander.set_list_row(None);
            }
        });
    }

    fn setup_clicks(weak: &Weak<Self>, item: &gtk4::ListItem, expander: &gtk4::TreeExpander) {
        let click = gtk4::GestureClick::builder().button(gdk::BUTTON_PRIMARY).build();
        let (tree, list_item) = (weak.clone(), item.downgrade());
        click.connect_released(move |gesture, _, _, _| {
            let (Some(tree), Some(item)) = (tree.upgrade(), list_item.upgrade()) else { return };
            gesture.set_state(gtk4::EventSequenceState::Claimed);
            if let Some(widget) = gesture.widget() {
                widget.grab_focus();
            }
            tree.activate(item.position());
        });
        expander.add_controller(click);

        let secondary = gtk4::GestureClick::builder().button(gdk::BUTTON_SECONDARY).build();
        let (tree, list_item) = (weak.clone(), item.downgrade());
        secondary.connect_pressed(move |gesture, _, x, y| {
            let (Some(tree), Some(item)) = (tree.upgrade(), list_item.upgrade()) else { return };
            gesture.set_state(gtk4::EventSequenceState::Claimed);
            if let Some(widget) = gesture.widget() {
                tree.show_menu(item.position(), &widget, x, y);
            }
        });
        expander.add_controller(secondary);
    }

    fn setup_signals(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        self.list.connect_activate(move |_, position| {
            if let Some(tree) = weak.upgrade() {
                tree.activate(position);
            }
        });
        let weak = Rc::downgrade(self);
        self.tree.connect_items_changed(move |_, _, _, _| {
            let Some(tree) = weak.upgrade() else { return };
            if tree.sync_pending.replace(true) {
                return;
            }
            let weak = weak.clone();
            glib::idle_add_local_once(move || {
                if let Some(tree) = weak.upgrade() {
                    tree.sync_pending.set(false);
                    if tree.selection.selected() == gtk4::INVALID_LIST_POSITION {
                        tree.select_current();
                    }
                }
            });
        });
    }

    fn setup_keys(self: &Rc<Self>) {
        let keys = gtk4::ShortcutController::new();
        keys.set_propagation_phase(gtk4::PropagationPhase::Capture);
        for (accel, expand) in [("Right", true), ("Left", false)] {
            let weak = Rc::downgrade(self);
            let callback = gtk4::CallbackAction::new(move |_, _| {
                match weak.upgrade().is_some_and(|tree| tree.step(expand)) {
                    true => glib::Propagation::Stop,
                    false => glib::Propagation::Proceed,
                }
            });
            keys.add_shortcut(gtk4::Shortcut::new(gtk4::ShortcutTrigger::parse_string(accel), Some(callback)));
        }
        self.list.add_controller(keys);
    }

    fn step(&self, expand: bool) -> bool {
        let Some(row) = self.selection.selected_item().and_downcast::<gtk4::TreeListRow>() else { return false };
        if row.is_expandable() && row.is_expanded() != expand {
            row.set_expanded(expand);
            return true;
        }
        let Some(parent) = row.parent().filter(|_| !expand) else { return false };
        self.list
            .scroll_to(parent.position(), gtk4::ListScrollFlags::FOCUS | gtk4::ListScrollFlags::SELECT, None);
        true
    }

    fn activate(&self, position: u32) {
        let Some(row) = self.tree.row(position) else { return };
        self.selection.set_selected(position);
        if row.is_expandable() {
            row.set_expanded(!row.is_expanded());
        } else if let (Some(file), Some(on_open)) = (self.file_of(&row), self.on_open.get()) {
            on_open(file);
        }
    }

    fn show_menu(&self, position: u32, from: &gtk4::Widget, x: f64, y: f64) {
        let Some(row) = self.tree.row(position).filter(|row| !row.is_expandable()) else { return };
        let Some(point) = from.compute_point(&self.widget, &graphene::Point::new(x as f32, y as f32)) else { return };
        *self.menu_target.borrow_mut() = path_of(&row);
        self.menu
            .set_pointing_to(Some(&gdk::Rectangle::new(point.x() as i32, point.y() as i32, 1, 1)));
        self.menu.popup();
    }

    fn file_of(&self, row: &gtk4::TreeListRow) -> Option<gio::File> {
        path_of(row).map(|path| gio::File::for_path(self.folder.borrow().join(path)))
    }

    pub fn take_menu_target(&self) -> Option<gio::File> {
        let path = self.menu_target.take()?;
        Some(gio::File::for_path(self.folder.borrow().join(path)))
    }

    pub fn selected_file(&self) -> Option<gio::File> {
        let row = self.selection.selected_item().and_downcast::<gtk4::TreeListRow>()?;
        (!row.is_expandable()).then(|| self.file_of(&row)).flatten()
    }

    pub fn first_file(&self) -> Option<gio::File> {
        (0..self.tree.n_items())
            .filter_map(|i| self.tree.row(i))
            .find(|row| !row.is_expandable())
            .and_then(|row| self.file_of(&row))
    }

    pub fn set_files(&self, folder: &Path, files: Vec<PathBuf>) {
        if *self.folder.borrow() != folder {
            *self.folder.borrow_mut() = folder.to_path_buf();
            self.expanded.borrow_mut().clear();
            self.current.take();
        } else if *self.files.borrow() == files {
            return;
        } else {
            self.remember_expanded();
        }
        *self.files.borrow_mut() = files;
        self.rebuild();
    }

    pub fn set_query(&self, query: &str) {
        let query = query.trim().to_lowercase();
        if *self.query.borrow() == query {
            return;
        }
        self.remember_expanded();
        *self.query.borrow_mut() = query;
        self.rebuild();
    }

    fn remember_expanded(&self) {
        if !self.query.borrow().is_empty() {
            return;
        }
        let expanded = (0..self.tree.n_items())
            .filter_map(|i| self.tree.row(i))
            .filter(|row| row.is_expanded())
            .filter_map(|row| path_of(&row))
            .collect();
        *self.expanded.borrow_mut() = expanded;
    }

    fn rebuild(&self) {
        let query = self.query.borrow();
        let mut folder = Folder::default();
        for file in self.files.borrow().iter() {
            if query.is_empty() || file.to_string_lossy().to_lowercase().contains(query.as_str()) {
                folder.insert(file);
            }
        }
        let nodes: Vec<glib::Object> = folder.into_store().iter::<glib::Object>().flatten().collect();
        self.tree.set_autoexpand(!query.is_empty());
        self.store.splice(0, self.store.n_items(), &nodes);
        if query.is_empty() {
            for path in self.expanded.borrow().iter() {
                if let Some(row) = self.find(path, false) {
                    row.set_expanded(true);
                }
            }
        }
        let (icon, title) = if query.is_empty() {
            ("folder-documents-symbolic", "No Documents")
        } else {
            ("system-search-symbolic", "No Results Found")
        };
        self.empty.set_icon_name(Some(icon));
        self.empty.set_title(title);
        self.stack.set_visible_child_name(if nodes.is_empty() { "empty" } else { "files" });
        self.select_current();
    }

    fn find(&self, path: &Path, expand: bool) -> Option<gtk4::TreeListRow> {
        let mut store = self.store.clone();
        let mut row: Option<gtk4::TreeListRow> = None;
        let mut partial = PathBuf::new();
        for part in path.components() {
            partial.push(part);
            let index = index_in(&store, &partial)?;
            let next = match &row {
                None => self.tree.child_row(index)?,
                Some(parent) => {
                    if !parent.is_expanded() {
                        if !expand {
                            return None;
                        }
                        parent.set_expanded(true);
                    }
                    parent.child_row(index)?
                }
            };
            if let Some(children) = next.item().and_then(|item| children_of(&item)) {
                store = children;
            }
            row = Some(next);
        }
        row
    }

    fn select_current(&self) {
        let row = self.current.borrow().as_ref().and_then(|path| self.find(path, false));
        let position = row.map_or(gtk4::INVALID_LIST_POSITION, |row| row.position());
        if self.selection.selected() != position {
            self.selection.set_selected(position);
        }
    }

    pub fn show_current(&self, file: Option<&gio::File>) {
        let path = file
            .and_then(|f| f.path())
            .and_then(|p| p.strip_prefix(&*self.folder.borrow()).map(Path::to_path_buf).ok());
        if *self.current.borrow() == path {
            return;
        }
        self.current.replace(path.clone());
        if let Some(row) = path.and_then(|path| self.find(&path, true)) {
            self.list.scroll_to(row.position(), gtk4::ListScrollFlags::NONE, None);
        }
        self.select_current();
    }
}
