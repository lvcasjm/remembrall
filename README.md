# Remembrall

A CLI tool for recording consumed media, built in Rust.

## Disclaimer

I built this tool for myself, for a couple of reasons:
- I wanted to keep track of the media I was consuming, It's fun to look back on.
- I wanted an excuse to learn Rust.

With the above in mind, The only reason this is open source is because I enjoyed
building it and I figure that if someone else wants to use it then why not.

___

## Installation

### Prereqs
- Ensure rust installed including `cargo`
- Have a SQLite database ready, or let Remembrall create one during setup.

### Building and Installing
- `git clone {repo}` 
- `cd remembrall`
- cargo build
- cargo install --path .

## Usage

Run without arguments for the interactive menu:

```sh
remembrall
```

### Media

```sh
remembrall media list
remembrall media create
remembrall media delete [--id <ID>] [--yes]
```

`media create` assigns the entry to a category, and can create a new category
inline. `media list` is ordered oldest first, with the most recent entry last.

### Categories

```sh
remembrall category list
remembrall category create [--title <TITLE>] [--description <DESCRIPTION>]
remembrall category update [--id <ID>] [--title <TITLE>] [--description <DESCRIPTION>]
remembrall category delete [--id <ID>] [--yes]
```

Any missing category details are prompted for:

- `create` prompts for a title when `--title` is omitted; a missing
  `--description` is stored as empty.
- `update` runs interactively unless an id and at least one field are supplied.
- `delete` selects interactively when `--id` is omitted, and always confirms
  unless `--yes` is passed.

Deleting a category is blocked while media still references it.

On first run, categories for Movie, Game, Series and Book are seeded
automatically.

### Setup

```sh
remembrall setup
```

The database schema is migrated automatically when the application starts.

## Testing

Run the test suite:

```sh
cargo test
```

Coverage isn't built into Cargo. You can use an external tool such as [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov):

```sh
rustup component add llvm-tools-preview
cargo install cargo-llvm-cov
cargo llvm-cov
```

## Notes

A git hook can be added to ensure .sqlx files are generated pre-commit so that builds don't need a database to validate sql

```sh
$ echo "cargo sqlx prepare > /dev/null 2>&1; git add .sqlx > /dev/null" > .git/hooks/pre-commit
```
