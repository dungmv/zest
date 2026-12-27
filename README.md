# Zest

Zest is a local-first desktop API client for Windows, macOS, and Linux. It supports HTTP, GraphQL, WebSocket, gRPC, and Server-Sent Events (SSE).

Built in Rust with GPUI and `gpui-kit`, Zest stores requests and environments as YAML files that you can review and share through Git.

<p align="center">
  <img src="assets/screenshot.png" alt="Zest Application Screenshot" width="100%">
</p>

---

## ✨ Key Features

- **Workspaces and Git** — Drop a folder onto Zest, choose **Open Recent**, or use **Open Workspace from Git** to clone a repository. Review diffs, stage files, commit, browse history, switch branches, and fetch, pull, or push from the Git panel.
- **Request organization** — Drag requests and folders to reorder or nest them. Pin frequently used requests and save response examples alongside their requests.
- **Authentication and variables** — Inherit headers and authentication from the workspace or a folder. Use Basic auth, bearer tokens, or API keys. Reference environment variables with `{{name}}` and mark sensitive variables as secret.
- **Import and export** — Import OpenAPI 3.0/3.1 (JSON or YAML) and Postman Collection v2.1 (JSON). Export a workspace or folder to OpenAPI 3.0 (JSON or YAML). Export skips WebSocket and gRPC requests.
- **cURL** — Paste a cURL command into the URL field to populate a request. Right-click a request in the sidebar and choose **Copy as cURL** to copy the command.
- **Response inspection** — Switch between Pretty and Raw views, query JSON with JSONPath (for example, `$.data.items[*].id`), and preview images or HTML. The editor supports syntax highlighting and folding for JSON and XML. Large responses use a virtualized list without folding.
- **Scripting and tests** — Run JavaScript with QuickJS, use the `z.*` APIs and crypto helpers, and write test assertions. Dynamic variables include `{{$guid}}` and `{{$randomEmail}}`.
- **Appearance** — Choose **Light**, **Dark**, or **System (Follow OS)** in **Settings → General**. Switch between horizontal and vertical split layouts.

### Protocols

- **HTTP** — Send requests with query parameters, headers, cookies, and multipart bodies.
- **GraphQL** — Edit queries, variables, and the operation name. Choose **Fetch Schema** to introspect the endpoint and enable autocomplete for nested fields. The schema stays in memory for the session.
- **WebSocket** — Connect over `ws` or `wss`, send text or JSON messages, and inspect incoming and outgoing frames.
- **gRPC** — Load a schema through server reflection or a local `.proto` file and invoke unary or server-streaming methods.
- **SSE** — Follow server-sent events as they arrive in the frame log.

---

## 💾 Workspace Storage

Zest reads collections, environments, and workspace configuration directly from disk. The session response cache holds up to 100 entries with a 50 MiB budget. Zest also saves the last response for a request in a local `.loc` file.

### On-Disk Workspace Layout

```
my-workspace/
  workspace.yaml                 # version, name, headers & auth
  .gitignore                     # auto-managed: contains `.local/` and `*.loc`
  environments/
    local.yaml                   # shared definitions and non-secret initial values
    staging.yaml
  collections/
    auth/                        # group = directory
      _folder.yaml               # name, request order, headers and auth
      login.yaml                 # COMMIT: request + examples
      login.loc                  # GITIGNORE: last response cache (same stem as the yaml)
      refresh.yaml
    health/
      _folder.yaml
      healthz.yaml
  .local/                        # GITIGNORE: personal machine data
    secrets/local.yaml           # secret values and local overrides for this environment
    tmp/                         # staging area for atomic writes
    cookies.json                 # local cookie jar
    pins.yaml                    # ordered relative request paths
    state.yaml                   # active request, environment, layout, recents
```

Zest stores app preferences such as recent workspaces, theme, and Git settings in `zest/settings.json` under the OS configuration directory (`dirs::config_dir()`).

---

## 🤝 Git Collaboration Workflow

### What to Commit vs What to Gitignore

Share these files with your team after reviewing their contents.

- `workspace.yaml` stores the schema version, workspace name, shared headers, and authentication settings.
- `environments/*.yaml` stores variable definitions and initial values for non-secret variables. Variables marked `secret: true` omit the value.
- `collections/**/<slug>.yaml` stores requests, settings, scripts, and saved examples.
- `collections/**/_folder.yaml` stores the folder name, request order, headers, and authentication settings.

Keep `.local/` and `*.loc` out of Git. Zest adds both patterns to the workspace's `.gitignore`.

- `.local/secrets/<env>.yaml` stores secret values and current values for non-secret variables.
- `.local/cookies.json` stores the cookie jar.
- `.local/pins.yaml` stores pinned request paths. `.local/state.yaml` stores the active request and environment, recent requests, expanded folders, and layout.
- `*.loc` stores the last response as JSON. Text bodies are capped at 512 KiB. Bodies detected as binary are omitted.

> [!IMPORTANT]
> Use secret variables for credentials. Literal values in headers, authentication settings, and saved examples can appear in shared YAML. Git ignore rules do not affect files already tracked. Run `git ls-files -- .local "*.loc"` from the workspace root to check for tracked local data.

### Editing YAML by hand

- Zest writes YAML with two-space indentation, LF line endings, and a trailing newline.
- Request fields appear in this order when present — `name`, `method`, `url`, `protocol`, `grpc`, `graphql`, `ws_message_format`, `params`, `headers`, `auth`, `body`, `settings`, `script`, `examples`.
- Workspace, folder, request, and environment files reject unknown fields. Check the [YAML schema and examples](skills/zest/SKILL.md) before adding keys.
- Request filenames use slugs such as `login.yaml` and `login-2.yaml`. The matching response cache uses the same stem, for example `login.loc`.

### Saving and external changes

Zest stages writes in `.local/tmp/` and renames each staged file into place. If staging or renaming fails, it can fall back to a temporary file beside the destination. The retry helper makes up to four attempts per operation.

A background watcher reloads external edits. If an edit conflicts with pending changes, choose **Reload** to use the disk version or **Keep mine** to retain your edits. If a request file becomes invalid, the editor shows the parse error and keeps the last valid in-memory version when available.

---

## 🤖 AI-Assisted Workspace & Collection Authoring

An AI coding assistant can create workspaces, folders, environments, and requests by writing YAML files directly in your repository.

Install the [Zest agent skill](skills/zest/SKILL.md) from the project where you want to author requests.

```bash
npx skills add dungmv/zest
```

Ask your agent to use the Zest skill. For example, “Create a Zest GET request for `/v1/users` in the Users collection. Use our existing `base_url` and bearer-token variables.” The skill includes the native YAML schema and examples for HTTP, WebSocket, gRPC, GraphQL, and SSE.

For manual installation, copy the entire `skills/zest` folder into your agent's skills directory, such as `.agents/skills/zest` for Codex or `.claude/skills/zest` for Claude Code. Open the target workspace in Zest to review the generated requests.

---

## ⌨️ Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl + Enter` (or `Cmd + Enter`) | Send the active request. Use the **Cancel** button to stop a request in progress. |
| `Ctrl + Space` | Show completions in the editor |
| `Ctrl + K` (or `Cmd + K`) | Toggle Command Palette |
| `Ctrl + B` (or `Cmd + B`) | Toggle Sidebar visibility |
| `Ctrl + Shift + G` (or `Cmd + Shift + G`) | Toggle Git Source Control Panel (Commit, Diff, History, Branch) |
| `Ctrl + I` (or `Cmd + I`) | Open Import Modal (OpenAPI & Postman) |
| `Ctrl + ,` (or `Cmd + ,`) | Open Settings Modal |
| `Ctrl + [` (or `Cmd + [`) | Navigate back in request history |
| `Ctrl + ]` (or `Cmd + ]`) | Navigate forward in request history |
| `Escape` | Dismiss modal / Command Palette |

---

## Open a workspace from the terminal

```sh
zest .
zest "../My APIs"
zest
```

Pass one existing directory, relative to the shell or absolute. For example, use
`zest "C:\Projects\My APIs"` in Windows CMD or `zest "$HOME/Projects/My APIs"`
on macOS and Linux. Zest opens an existing workspace directly and asks before
initializing a new one. Without a path, it restores the previous session.

To make `zest` available from any directory, choose the setup for your installation.

- **Windows** — Leave **Add Zest to PATH** checked in the installer, then
  open a new CMD window and run `where zest`. Setup updates the user PATH.
  Uninstalling removes only the entry added by setup. For a portable build,
  add the directory containing `zest.exe` to your user PATH manually.
- **macOS** — Move Zest to Applications and open **Settings → General →
  Install 'zest' command in PATH**. Review the shell profile shown in the
  dialog and confirm. Zest creates `~/.local/bin/zest` and adds a PATH rule
  for zsh, bash or fish. Open a new terminal and run `command -v zest`.
  For other shells, run `mkdir -p "$HOME/.local/bin"` and
  `ln -s /Applications/Zest.app/Contents/MacOS/zest "$HOME/.local/bin/zest"`,
  then add that directory to your shell's PATH.
- **Linux** — The installer places `zest` in `~/.local/bin` for a user install
  or `/usr/local/bin` for a system install.

On macOS and Linux, if `command -v zest` cannot find the user installation,
add `export PATH="$HOME/.local/bin:$PATH"` to your shell profile (for example,
`~/.zshrc` or `~/.bashrc`) and open a new terminal.

## 🚀 Building & Running

### Requirements
- Rust 1.100 or newer (2021 edition)
- Windows, macOS, or Linux. For Ubuntu build dependencies, see the [Linux setup in the release workflow](.github/workflows/release.yml#L59).
- Git for source control features and fetching build dependencies

### Run Development
```bash
cargo run -p zest
cargo run -p zest -- "../My APIs"
```

### Build Optimized Release
```bash
cargo build --release -p zest
```

### Run Test Suite
```bash
cargo test --workspace
```

### Run Linter
```bash
cargo clippy --workspace --all-targets -- -D warnings
```
