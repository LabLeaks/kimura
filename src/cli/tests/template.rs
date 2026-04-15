/**
@module KIMURA.TESTS.TEMPLATES
Integration tests that verify template listing, creation, resolution, and default-template behavior.
*/
// @fileimplements KIMURA.TESTS.TEMPLATES
mod common;

use std::fs;

use common::*;

// @verifies TEMPLATE.LIST.RENDERS_AVAILABLE_TEMPLATES_WITH_DEFAULT_MARKER
#[test]
fn template_list_renders_available_templates_and_marks_default() {
    let repo_root = unique_temp_dir("template-list");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);

    run_ok(&repo_root, &["template", "create", "review"]);
    let config_path = repo_root.join(".kimura.toml");
    let config = fs::read_to_string(&config_path)
        .unwrap_or_else(|err| panic!("failed to read config {}: {err}", config_path.display()));
    let updated = config.replace(
        "default_template = \".kimura/templates/default.toml\"",
        "default_template = \".kimura/templates/review.toml\"",
    );
    assert_ne!(
        updated, config,
        "expected to rewrite default template setting"
    );
    fs::write(&config_path, updated)
        .unwrap_or_else(|err| panic!("failed to write config {}: {err}", config_path.display()));

    let output = run_ok(&repo_root, &["template", "list"]);
    assert!(output.contains("Templates:"));
    assert!(output.contains(&format!(
        "- default: {}",
        normalized_path_string(
            &repo_root
                .join(".kimura")
                .join("templates")
                .join("default.toml")
        )
    )));
    assert!(output.contains(&format!(
        "- review (default): {}",
        normalized_path_string(
            &repo_root
                .join(".kimura")
                .join("templates")
                .join("review.toml")
        )
    )));
}

// @verifies TEMPLATE.CREATE_AND_SHOW.WRITE_PATHS_TO_STDOUT_AND_GUIDANCE_TO_STDERR
#[test]
fn template_create_and_show_keep_paths_on_stdout_and_guidance_on_stderr() {
    let repo_root = unique_temp_dir("template-stdout-stderr");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);

    let create = run_cli(&repo_root, &["template", "create", "review"]);
    assert!(create.status.success(), "{}", combined_output(&create));
    let create_stdout = String::from_utf8_lossy(&create.stdout);
    let create_stderr = String::from_utf8_lossy(&create.stderr);
    assert_eq!(
        create_stdout.trim(),
        normalized_path_string(
            &repo_root
                .join(".kimura")
                .join("templates")
                .join("review.toml")
        )
    );
    assert!(create_stderr.contains("Created template `review`"));
    assert!(create_stderr.contains("kimura template show review --open"));

    let show = run_cli(&repo_root, &["template", "show", "review"]);
    assert!(show.status.success(), "{}", combined_output(&show));
    let show_stdout = String::from_utf8_lossy(&show.stdout);
    let show_stderr = String::from_utf8_lossy(&show.stderr);
    assert_eq!(
        show_stdout.trim(),
        normalized_path_string(
            &repo_root
                .join(".kimura")
                .join("templates")
                .join("review.toml")
        )
    );
    assert!(show_stderr.contains("Resolved template `review`"));
    assert!(show_stderr.contains("kimura template show review --open"));
}

// @verifies TEMPLATE.OPEN.PREFERS_VISUAL_OVER_EDITOR
#[test]
fn template_open_prefers_visual_over_editor() {
    let repo_root = unique_temp_dir("template-open-editor-order");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);

    let marker = repo_root.join("editor-marker.txt");
    let visual = repo_root.join("visual.sh");
    let editor = repo_root.join("editor.sh");
    write_executable_script(
        &visual,
        "#!/bin/sh\nprintf 'VISUAL:%s\\n' \"$1\" >> \"$MARKER_FILE\"\n",
    );
    write_executable_script(
        &editor,
        "#!/bin/sh\nprintf 'EDITOR:%s\\n' \"$1\" >> \"$MARKER_FILE\"\n",
    );

    let marker_value = marker.display().to_string();
    let visual_value = visual.display().to_string();
    let editor_value = editor.display().to_string();
    let output = run_ok_with_env(
        &repo_root,
        &["template", "show", "default", "--open"],
        &[
            ("MARKER_FILE", &marker_value),
            ("VISUAL", &visual_value),
            ("EDITOR", &editor_value),
        ],
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        stdout.trim(),
        normalized_path_string(
            &repo_root
                .join(".kimura")
                .join("templates")
                .join("default.toml")
        )
    );
    assert!(stderr.contains("Opening template `default` with VISUAL/EDITOR."));

    let marker_contents = fs::read_to_string(&marker)
        .unwrap_or_else(|err| panic!("failed to read marker {}: {err}", marker.display()));
    assert!(marker_contents.contains("VISUAL:"));
    assert!(!marker_contents.contains("EDITOR:"));
    assert!(marker_contents.contains(&normalized_path_string(
        &repo_root
            .join(".kimura")
            .join("templates")
            .join("default.toml")
    )));
}
