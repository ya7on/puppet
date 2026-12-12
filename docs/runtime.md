# Runtime behavior

The [CLI](puppet-cli/README.md) and [parser](puppet-parser/README.md) run independently.

## CLI

1. `puppet bake` looks for an input path in the command-line arguments and then
   in `PUPPET_INPUT`. If neither supplies a path, the CLI reports an error and exits.
2. If a path is available, the CLI prints it and exits. It does not read the file,
   call the parser, or write a `.glb` file.

## Parser

The caller passes source text to the parser and receives a document or a list
of errors. The caller decides where to display diagnostics.
