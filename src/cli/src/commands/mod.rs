/**
@module KIMURA.EDGE.COMMANDS
Translates concrete CLI verbs into calls on owned runtime and domain modules without becoming a second policy layer.
*/
// @implements KIMURA.EDGE.COMMANDS
/**
@module KIMURA.EDGE.COMMANDS.REGISTRY
Collects the concrete command modules so the CLI edge has one routing surface while ownership stays in the leaf handlers.
*/
// @implements KIMURA.EDGE.COMMANDS.REGISTRY
pub mod init;
pub mod local;
pub mod rollup;
pub mod shell;
pub mod task;
pub mod template;
pub mod watch;
