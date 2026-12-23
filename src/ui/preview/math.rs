use math_core::{LatexToMathML, MathCoreConfig, MathDisplay, MaxExpansions, TaggingStrategy};

use crate::utils::html_escape;

const STACK_SIZE: usize = 256 * 1024 * 1024;
const MAX_FORMULA_LEN: usize = 4000;
const MAX_NESTING: usize = 100;
const MAX_EXPANSIONS: u32 = 50;

pub struct Formula {
    pub latex: String,
    pub display: bool,
}

impl Formula {
    fn mode(&self) -> MathDisplay {
        if self.display { MathDisplay::Block } else { MathDisplay::Inline }
    }

    fn wrap(&self, mathml: Option<String>) -> String {
        let kind = if self.display { "math-display" } else { "math-inline" };
        match mathml {
            Some(mathml) => format!("<span class=\"math {kind}\">{mathml}</span>"),
            None => {
                let fence = if self.display { "$$" } else { "$" };
                format!("<span class=\"math-error {kind}\">{fence}{}{fence}</span>", html_escape(&self.latex))
            }
        }
    }
}

fn nesting(latex: &str) -> usize {
    let mut depth: usize = 0;
    let mut deepest = 0;
    for byte in latex.bytes() {
        match byte {
            b'{' => depth += 1,
            b'}' => depth = depth.saturating_sub(1),
            _ => {}
        }
        deepest = deepest.max(depth);
    }
    deepest
}

fn convert(formulas: &[Formula]) -> Vec<Option<String>> {
    let config = MathCoreConfig {
        global_group: true,
        tags: TaggingStrategy::None,
        max_expansions: MaxExpansions(MAX_EXPANSIONS),
        ..Default::default()
    };
    let Ok(converter) = LatexToMathML::new(config, Vec::new()) else { return Vec::new() };
    let mut document = converter.document_converter();
    formulas
        .iter()
        .map(|formula| {
            let latex = formula.latex.as_str();
            if latex.len() > MAX_FORMULA_LEN || nesting(latex) > MAX_NESTING {
                return None;
            }
            document
                .convert(latex, formula.mode())
                .or_else(|_| document.convert(&latex.replace("\\newcommand", "\\renewcommand"), formula.mode()))
                .ok()
                .map(|result| result.mathml)
        })
        .collect()
}

pub fn render(formulas: &[Formula]) -> Vec<String> {
    if formulas.is_empty() {
        return Vec::new();
    }
    let converted = std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(STACK_SIZE)
            .spawn_scoped(scope, || convert(formulas))
            .ok()
            .and_then(|thread| thread.join().ok())
            .unwrap_or_default()
    });
    let mut converted = converted.into_iter();
    formulas.iter().map(|formula| formula.wrap(converted.next().flatten())).collect()
}
