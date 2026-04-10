pub fn print_usage() {
    eprintln!(
        "tjj (Rust CLI scaffold)\n\n\
Usage:\n\
  tjj init [--profile <adopter|testbed>] [--repo-id <id>] [--codex] [--vcs <git|jj>]\n\
  tjj do <description>\n\
  tjj do --this\n\
  tjj do --try <id>\n\
  tjj try <description>\n\
  tjj done\n\
  tjj task create <title...> [--template <name|path>] [--parent <task-id> | --no-parent]\n\
  tjj task start <task-id>\n\
  tjj task status\n\
  tjj task show <task-id>\n\
  tjj task audit <task-id> <acceptance-id> --summary <text> [--verdict <pass|fail>] [--auditor-profile <name>]\n\
  tjj task cancel <task-id> [--no-archive]\n\
  tjj task close <task-id> [--note <text>]\n\
  tjj template list\n\
  tjj template show <name|path> [--verbose] [--open]\n\
  tjj template create <name> [--from <name|path>] [--open]\n\
  tjj watch start [--poll-ms <milliseconds>] [--add <matcher>] [--ignore <matcher>]\n\
  tjj watch add <matcher> [<matcher>...]\n\
  tjj watch remove <matcher> [<matcher>...]\n\
  tjj watch list\n\
  tjj watch status\n\
  tjj watch stop\n"
    );
}
