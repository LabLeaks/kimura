/**
@module KIMURA.EDGE.COMMANDS.TEMPLATE
Template command edge handlers that translate list, show, create, and open actions into template-domain calls.
*/
// @fileimplements KIMURA.EDGE.COMMANDS.TEMPLATE
use std::fs;
use std::process::ExitCode;

use clap::{Args, Subcommand};

use crate::config::{find_repo_root, load_repo_config};
use crate::error::{KimuraError, Result};
use crate::render::{
    render_template_created_message, render_template_list, render_template_opening_message,
    render_template_resolved_message,
};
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
    println!("{}", render_template_list(&templates, &default_path));
    Ok(ExitCode::SUCCESS)
}

fn run_show(args: TemplateShowArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let path = require_template_path(&repo_root, &config, &args.name)?;

    if args.verbose {
        let contents = fs::read_to_string(&path).map_err(|source| KimuraError::Io {
            context: format!("reading {}", path.display()),
            source,
        })?;
        eprintln!("{}", render_template_resolved_message(&args.name, &path));
        print!("{contents}");
    } else {
        eprintln!("{}", render_template_resolved_message(&args.name, &path));
        println!("{}", path.display());
    }

    if args.open {
        eprintln!("{}", render_template_opening_message(&args.name));
        open_in_editor(&path)?;
    }

    Ok(ExitCode::SUCCESS)
}

fn run_create(args: TemplateCreateArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let path = create_template(&repo_root, &config, &args.name, args.from.as_deref())?;
    eprintln!("{}", render_template_created_message(&args.name, &path));
    println!("{}", path.display());

    if args.open {
        eprintln!("{}", render_template_opening_message(&args.name));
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
