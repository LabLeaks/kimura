/**
@module KIMURA.EDGE.RENDER.TEMPLATE
Renders template listing, resolution, creation, and editor-opening messages for the CLI edge.
*/
// @fileimplements KIMURA.EDGE.RENDER.TEMPLATE
use std::path::{Path, PathBuf};

pub fn render_template_list(templates: &[(String, PathBuf)], default_path: &Path) -> String {
    if templates.is_empty() {
        return "Templates: (none)".to_string();
    }

    let mut lines = vec!["Templates:".to_string()];
    for (name, path) in templates {
        if path == default_path {
            lines.push(format!("- {name} (default): {}", path.display()));
        } else {
            lines.push(format!("- {name}: {}", path.display()));
        }
    }
    lines.join("\n")
}

pub fn render_template_resolved_message(name: &str, path: &Path) -> String {
    format!(
        "Resolved template `{name}` at {}. Edit it with `kimura template show {name} --open`.",
        path.display()
    )
}

pub fn render_template_created_message(name: &str, path: &Path) -> String {
    format!(
        "Created template `{name}` at {}. Edit it with `kimura template show {name} --open`, or next time run `kimura template create {name} --open` to open it immediately.",
        path.display()
    )
}

pub fn render_template_opening_message(name: &str) -> String {
    format!("Opening template `{name}` with VISUAL/EDITOR.")
}
