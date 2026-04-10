use std::fs;
use std::process::ExitCode;

use clap::{Args, Subcommand};

use crate::config::{find_repo_root, load_repo_config};
use crate::error::{Result, TjjError};
use crate::template::{
    create_template, default_template_path, list_templates, open_in_editor, require_template_path,
};

#[derive(Debug, Subcommand)]
pub enum TemplateCommand {
    List,
    Show(TemplateShowArgs),
    Create(TemplateCreateArgs),
}

#[derive(Debug, Args)]
pub struct TemplateShowArgs {
    #[arg(value_name = "name|path")]
    pub name: String,

    #[arg(long)]
    pub verbose: bool,

    #[arg(long)]
    pub open: bool,
}

#[derive(Debug, Args)]
pub struct TemplateCreateArgs {
    #[arg(value_name = "name")]
    pub name: String,

    #[arg(long = "from")]
    pub from: Option<String>,

    #[arg(long)]
    pub open: bool,
}

fn run_list() -> Result<ExitCode> {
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

fn run_show(args: TemplateShowArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let path = require_template_path(&repo_root, &config, &args.name)?;

    if args.verbose {
        let contents = fs::read_to_string(&path).map_err(|source| TjjError::Io {
            context: format!("reading {}", path.display()),
            source,
        })?;
        eprintln!(
            "Resolved template `{}` at {}. Edit it with `tjj template show {} --open`.",
            args.name,
            path.display(),
            args.name
        );
        print!("{contents}");
    } else {
        eprintln!(
            "Resolved template `{}` at {}. Edit it with `tjj template show {} --open`.",
            args.name,
            path.display(),
            args.name
        );
        println!("{}", path.display());
    }

    if args.open {
        eprintln!("Opening template `{}` with VISUAL/EDITOR.", args.name);
        open_in_editor(&path)?;
    }

    Ok(ExitCode::SUCCESS)
}

fn run_create(args: TemplateCreateArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let path = create_template(&repo_root, &config, &args.name, args.from.as_deref())?;
    eprintln!(
        "Created template `{}` at {}. Edit it with `tjj template show {} --open`, or next time run `tjj template create {} --open` to open it immediately.",
        args.name,
        path.display(),
        args.name,
        args.name
    );
    println!("{}", path.display());

    if args.open {
        eprintln!("Opening template `{}` with VISUAL/EDITOR.", args.name);
        open_in_editor(&path)?;
    }

    Ok(ExitCode::SUCCESS)
}

pub fn run(command: TemplateCommand) -> Result<ExitCode> {
    match command {
        TemplateCommand::List => run_list(),
        TemplateCommand::Show(args) => run_show(args),
        TemplateCommand::Create(args) => run_create(args),
    }
}
