use std::fs;
use std::process::ExitCode;

use crate::config::{find_repo_root, load_repo_config};
use crate::error::{Result, TjjError, UsageError};
use crate::template::{
    create_template, default_template_path, list_templates, open_in_editor, require_template_path,
};
use crate::usage::print_usage;

struct TemplateShowArgs {
    name: String,
    verbose: bool,
    open: bool,
}

impl TemplateShowArgs {
    fn parse(args: &[String]) -> Result<Self> {
        let Some(name) = args.first() else {
            return Err(UsageError::TemplateRequiresName {
                command: "template show",
            }
            .into());
        };

        let mut parsed = Self {
            name: name.clone(),
            verbose: false,
            open: false,
        };
        let mut idx = 1usize;
        while idx < args.len() {
            match args[idx].as_str() {
                "--verbose" => {
                    parsed.verbose = true;
                    idx += 1;
                }
                "--open" => {
                    parsed.open = true;
                    idx += 1;
                }
                other => {
                    return Err(UsageError::InvalidTemplateFlag {
                        flag: other.to_string(),
                    }
                    .into())
                }
            }
        }
        Ok(parsed)
    }
}

struct TemplateCreateArgs {
    name: String,
    from: Option<String>,
    open: bool,
}

impl TemplateCreateArgs {
    fn parse(args: &[String]) -> Result<Self> {
        let Some(name) = args.first() else {
            return Err(UsageError::TemplateRequiresName {
                command: "template create",
            }
            .into());
        };

        let mut parsed = Self {
            name: name.clone(),
            from: None,
            open: false,
        };
        let mut idx = 1usize;
        while idx < args.len() {
            match args[idx].as_str() {
                "--from" => {
                    let Some(value) = args.get(idx + 1) else {
                        return Err(UsageError::MissingFlagValue { flag: "--from" }.into());
                    };
                    parsed.from = Some(value.clone());
                    idx += 2;
                }
                flag if flag.starts_with("--from=") => {
                    let value = flag.trim_start_matches("--from=");
                    if value.is_empty() {
                        return Err(UsageError::MissingFlagValue { flag: "--from" }.into());
                    }
                    parsed.from = Some(value.to_string());
                    idx += 1;
                }
                "--open" => {
                    parsed.open = true;
                    idx += 1;
                }
                other => {
                    return Err(UsageError::InvalidTemplateFlag {
                        flag: other.to_string(),
                    }
                    .into())
                }
            }
        }
        Ok(parsed)
    }
}

fn run_list(args: &[String]) -> Result<ExitCode> {
    if !args.is_empty() {
        return Err(UsageError::UnexpectedArguments {
            command: "template list",
        }
        .into());
    }
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let default_path = default_template_path(&repo_root, &config);
    let templates = list_templates(&repo_root, &config)?;
    if templates.is_empty() {
        println!("Templates: (none)");
        return Ok(ExitCode::SUCCESS);
    }

    println!("Templates:");
    for (name, path) in templates {
        if path == default_path {
            println!("- {name} (default): {}", path.display());
        } else {
            println!("- {name}: {}", path.display());
        }
    }

    Ok(ExitCode::SUCCESS)
}

fn run_show(args: &[String]) -> Result<ExitCode> {
    let parsed = TemplateShowArgs::parse(args)?;
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let path = require_template_path(&repo_root, &config, &parsed.name)?;

    if parsed.verbose {
        let contents = fs::read_to_string(&path).map_err(|source| TjjError::Io {
            context: format!("reading {}", path.display()),
            source,
        })?;
        eprintln!(
            "Resolved template `{}` at {}. Edit it with `tjj template show {} --open`.",
            parsed.name,
            path.display(),
            parsed.name
        );
        print!("{contents}");
    } else {
        eprintln!(
            "Resolved template `{}` at {}. Edit it with `tjj template show {} --open`.",
            parsed.name,
            path.display(),
            parsed.name
        );
        println!("{}", path.display());
    }

    if parsed.open {
        eprintln!("Opening template `{}` with VISUAL/EDITOR.", parsed.name);
        open_in_editor(&path)?;
    }

    Ok(ExitCode::SUCCESS)
}

fn run_create(args: &[String]) -> Result<ExitCode> {
    let parsed = TemplateCreateArgs::parse(args)?;
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let path = create_template(&repo_root, &config, &parsed.name, parsed.from.as_deref())?;
    eprintln!(
        "Created template `{}` at {}. Edit it with `tjj template show {} --open`, or next time run `tjj template create {} --open` to open it immediately.",
        parsed.name,
        path.display(),
        parsed.name,
        parsed.name
    );
    println!("{}", path.display());

    if parsed.open {
        eprintln!("Opening template `{}` with VISUAL/EDITOR.", parsed.name);
        open_in_editor(&path)?;
    }

    Ok(ExitCode::SUCCESS)
}

pub fn run(args: &[String]) -> Result<ExitCode> {
    let Some((subcommand, rest)) = args.split_first() else {
        print_usage();
        return Ok(ExitCode::from(2));
    };

    match subcommand.as_str() {
        "list" => run_list(rest),
        "show" => run_show(rest),
        "create" => run_create(rest),
        _ => {
            print_usage();
            Ok(ExitCode::from(2))
        }
    }
}
