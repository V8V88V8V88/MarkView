// Colors from libadwaita 1.10's stylesheet (_colors.scss, _palette.scss).
struct Palette {
    bg: &'static str,
    fg: &'static str,
    success_bg: &'static str,
    warning_bg: &'static str,
    error_bg: &'static str,
    standalone: &'static str,
}

const DARK: Palette = Palette {
    bg: "#1d1d20",
    fg: "#ffffff",
    success_bg: "#26a269",
    warning_bg: "#cd9309",
    error_bg: "#c01c28",
    standalone: "max(l, 0.85) a b",
};

const LIGHT: Palette = Palette {
    bg: "#ffffff",
    fg: "rgb(0 0 6 / 80%)",
    success_bg: "#2ec27e",
    warning_bg: "#e5a50a",
    error_bg: "#e01b24",
    standalone: "min(l, 0.5) a b",
};

#[derive(Clone, PartialEq)]
pub struct PreviewTheme {
    pub dark: bool,
    pub accent: String,
    pub accent_bg: String,
    pub print_accent: String,
    pub font_family: String,
    pub font_size_px: f64,
    pub mono_family: String,
}

impl PreviewTheme {
    pub fn background(&self) -> gtk4::gdk::RGBA {
        gtk4::gdk::RGBA::parse(if self.dark { DARK.bg } else { LIGHT.bg })
            .unwrap_or(gtk4::gdk::RGBA::WHITE)
    }
}

fn css_string(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

fn palette_vars(p: &Palette, dark: bool) -> String {
    let standalone = |c: &str| format!("oklab(from {c} {})", p.standalone);
    format!(
        "color-scheme: {scheme};
            --bg: {bg}; --fg: {fg}; --heading: var(--fg);
            --muted: color-mix(in srgb, var(--fg) 55%, transparent);
            --rule: color-mix(in srgb, var(--fg) 15%, transparent);
            --surface: color-mix(in srgb, var(--fg) 4%, transparent);
            --code-bg: color-mix(in srgb, var(--fg) 8%, transparent);
            --note: {note}; --tip: {tip}; --important: {important};
            --warning: {warning}; --caution: {caution};",
        scheme = if dark { "dark" } else { "light" },
        bg = p.bg,
        fg = p.fg,
        note = standalone("#3584e4"),
        tip = standalone(p.success_bg),
        important = standalone("#9141ac"),
        warning = standalone(p.warning_bg),
        caution = standalone(p.error_bg),
    )
}

pub fn theme_variables(t: &PreviewTheme) -> String {
    let p = if t.dark { &DARK } else { &LIGHT };
    format!(
        ":root {{ {vars}
            --accent: {accent}; --accent-bg: {accent_bg};
            --font: {font}, 'Adwaita Sans', 'Cantarell', system-ui, sans-serif;
            --font-size: {size:.2}px;
            --mono: {mono}, 'Adwaita Mono', 'Source Code Pro', monospace; }}
        @media print {{ :root {{ {print_vars} --accent: {print_accent}; --font-size: 11pt; }} }}",
        vars = palette_vars(p, t.dark),
        accent = t.accent,
        accent_bg = t.accent_bg,
        font = css_string(&t.font_family),
        size = t.font_size_px,
        mono = css_string(&t.mono_family),
        print_vars = palette_vars(&LIGHT, false),
        print_accent = t.print_accent,
    )
}

pub const PREVIEW_CSS: &str = r#"
    html { background: var(--bg); min-height: 100%; }
    body { font-family: var(--font); font-size: var(--font-size); line-height: 1.65;
        padding: 18px 28px; margin: 0; color: var(--fg); background: var(--bg);
        overflow-wrap: break-word; }
    ::selection { background: color-mix(in srgb, var(--accent-bg) 25%, transparent); }
    h1,h2,h3,h4,h5,h6 { color: var(--heading); margin: 1.3em 0 0.5em; font-weight: 700; line-height: 1.25; }
    body > :first-child { margin-top: 0.4em; }
    h1 { font-size: 1.85em; border-bottom: 1px solid var(--rule); padding-bottom: 0.3em; }
    h2 { font-size: 1.45em; border-bottom: 1px solid var(--rule); padding-bottom: 0.25em; }
    h3 { font-size: 1.2em; }
    p { margin: 0.65em 0; }
    a { color: var(--accent); text-decoration: none; }
    a:hover { text-decoration: underline; }
    code { font-family: var(--mono); background: var(--code-bg); padding: 0.15em 0.4em; border-radius: 6px; font-size: 0.9em; }
    pre { line-height: 1.45; background: var(--code-bg); padding: 12px 16px; border-radius: 12px; overflow-x: auto; }
    pre code { background: none; padding: 0; font-size: 0.88em; }
    blockquote { border-left: 3px solid var(--accent); margin: 0.9em 0; padding: 0.35em 1em; color: var(--muted);
        background: var(--surface); border-radius: 0 12px 12px 0; }
    ul,ol { padding-left: 1.8em; }
    li { margin: 0.25em 0; }
    hr { border: none; border-top: 1px solid var(--rule); margin: 1.6em 0; }
    table { border-collapse: separate; border-spacing: 0; width: 100%; margin: 1em 0;
        border: 1px solid var(--rule); border-radius: 12px; overflow: hidden; }
    th,td { padding: 8px 12px; text-align: left; border-bottom: 1px solid var(--rule); }
    th + th, td + td { border-left: 1px solid var(--rule); }
    tr:last-child td { border-bottom: none; }
    th { background: var(--surface); font-weight: 700; }
    img { max-width: 100%; border-radius: 8px; }
    kbd { font-family: var(--mono); font-size: 0.85em; padding: 0.1em 0.45em; border-radius: 6px;
        border: 1px solid var(--rule); box-shadow: inset 0 -1px 0 var(--rule); }
    mark { background: color-mix(in srgb, var(--warning) 40%, transparent); color: inherit; border-radius: 3px; }
    .placeholder { color: var(--muted); text-align: center; margin-top: 30vh; font-size: 1.1em; }

    .plain-text { font-family: var(--mono); font-size: 0.9em; line-height: 1.5;
        white-space: pre-wrap; overflow-wrap: anywhere; tab-size: 4; }
    .metadata { background: var(--surface); border: 1px dashed var(--rule); border-radius: 12px;
        padding: 12px; margin-bottom: 20px; font-family: var(--mono); font-size: 0.85em;
        color: var(--muted); white-space: pre-wrap; }
    .metadata::before { content: "Metadata"; display: block; font-family: var(--font); font-size: 0.8em;
        font-weight: 700; margin-bottom: 6px; opacity: 0.8; }
    blockquote[class^="markdown-alert-"] { color: inherit; border-left-width: 4px; }
    blockquote[class^="markdown-alert-"]::before { display: block; font-weight: 700; margin-bottom: 0.2em; }
    blockquote.markdown-alert-note { border-left-color: var(--note); }
    blockquote.markdown-alert-note::before { content: "Note"; color: var(--note); }
    blockquote.markdown-alert-tip { border-left-color: var(--tip); }
    blockquote.markdown-alert-tip::before { content: "Tip"; color: var(--tip); }
    blockquote.markdown-alert-important { border-left-color: var(--important); }
    blockquote.markdown-alert-important::before { content: "Important"; color: var(--important); }
    blockquote.markdown-alert-warning { border-left-color: var(--warning); }
    blockquote.markdown-alert-warning::before { content: "Warning"; color: var(--warning); }
    blockquote.markdown-alert-caution { border-left-color: var(--caution); }
    blockquote.markdown-alert-caution::before { content: "Caution"; color: var(--caution); }
    sup.footnote-reference a { text-decoration: none; }
    .footnote-definition { font-size: 0.9em; color: var(--muted); margin: 0.4em 0; }
    .footnote-definition:first-of-type { border-top: 1px solid var(--rule); padding-top: 1em; margin-top: 2em; }
    .footnote-definition p { display: inline; }
    .footnote-definition-label { margin-right: 0.4em; }
    dt { font-weight: 700; margin-top: 0.6em; }
    dd { margin: 0.2em 0 0.4em 1.8em; }
    li:has(> input[type="checkbox"]) { list-style: none; }
    li > input[type="checkbox"] { margin: 0 0.5em 0 -1.4em; vertical-align: middle; accent-color: var(--accent); }
    sup, sub { line-height: 0; }
    .math-error { font-family: var(--mono); font-size: 0.9em; color: var(--muted); }
    .math-display { display: block; text-align: center; margin: 1em 0; padding: 0.3em 0; overflow: auto hidden; }

    @media print {
        html, body { background: #fff !important; min-height: 0; }
        body { padding: 0 !important; max-width: none !important; margin: 0 !important; }
        * { -webkit-print-color-adjust: exact; print-color-adjust: exact; }
        h1, h2, h3, h4, h5, h6 { break-after: avoid; }
        pre, blockquote, tr, img { break-inside: avoid; }
        pre, pre code { white-space: pre-wrap; overflow-wrap: anywhere; overflow: visible; }
        .math-display { break-inside: avoid; overflow: visible; }
        a { color: var(--accent); }
    }
"#;

pub const MATH_CSS: &str = r#"
    math { font-family: "Latin Modern Math", "STIX Two Math", "Cambria Math", "Noto Sans Math", "DejaVu Math TeX Gyre", math; font-size: 1.1em; }
    mtd {
        padding: 0.5ex 0.5em;
    }
    mtr > mtd:first-child {
        padding-left: 0;
    }
    mtr > mtd:last-child {
        padding-right: 0;
    }
    @supports (not (-webkit-backdrop-filter: blur(1px))) and
        (not (-moz-appearance: none)) {
        menclose {
            position: relative;
            padding: 0.5ex 0;
        }
        menclose[notation~="box" i] {
            border: 0.04em solid;
            padding: 0.3rem;
        }
        menclose[notation~="actuarial" i] {
            padding: 0.03889rem 0.03889rem 0 0.03889rem;
            border-width: 0.08em 0.08em 0em 0em;
            border-style: solid;
            margin-right: 0.03889rem;
        }
        menclose[notation~="phasorangle" i] {
            border-bottom: 0.067em solid;
            padding: 0.2em 0.2em 0.1em 0.6em;
        }
        mrow.menclose-phasorangle {
            display: inline-block;
            position: absolute;
            left: 0.5px;
            bottom: -0.04em;
            height: 100%;
            aspect-ratio: 0.5;
            background-color: currentcolor;
            clip-path: polygon(
                0.05em 100%,
                0 calc(100% - 0.05em),
                calc(100% - 0.05em) 0,
                100% 0.05em
            );
        }
        mrow.menclose-updiagonalstrike,
        mrow.menclose-downdiagonalstrike {
            display: inline-block;
            position: absolute;
            left: 0.5px;
            bottom: 0;
            width: 100%;
            height: 100%;
            background-color: currentcolor;
        }
        mrow.menclose-updiagonalstrike {
            clip-path: polygon(
                0.05em 100%,
                0 calc(100% - 0.05em),
                calc(100% - 0.05em) 0,
                100% 0.05em
            );
        }
        mrow.menclose-downdiagonalstrike {
            clip-path: polygon(
                0em 0.05em,
                0.05em 0em,
                100% calc(100% - 0.05em),
                calc(100% - 0.05em) 100%
            );
        }
        mover[accent="true" i] > mo:nth-child(2) {
            margin-bottom: 0.15ex;
        }
    }
"#;

pub const APP_CSS: &str = r#"
    .style-switcher { margin: 6px 0 9px; }
    .style-switcher checkbutton {
        padding: 1px; min-width: 44px; min-height: 44px;
        border-radius: 9999px; background-clip: content-box;
        box-shadow: inset 0 0 0 1px color-mix(in srgb, currentColor 15%, transparent);
    }
    .style-switcher checkbutton:checked { box-shadow: inset 0 0 0 2px var(--accent-bg-color); }
    .style-switcher checkbutton.follow { background-image: linear-gradient(to bottom right, #fff 49.99%, #202020 50.01%); }
    .style-switcher checkbutton.light { background-color: #fff; }
    .style-switcher checkbutton.dark { background-color: #202020; }
    .style-switcher checkbutton radio {
        -gtk-icon-source: none; border: none; box-shadow: none; background: none;
        min-width: 12px; min-height: 12px; padding: 2px; margin: 0;
        transform: translate(27px, 14px);
    }
    .style-switcher checkbutton radio:checked {
        -gtk-icon-source: -gtk-icontheme("object-select-symbolic");
        background-color: var(--accent-bg-color); color: var(--accent-fg-color);
        border-radius: 9999px;
    }
"#;
