# Zest Workspace Files

A workspace can contain these files. For a new workspace, start with `workspace.yaml` and `collections/`. Add environments and folder metadata as needed.

```
my-workspace/
├── workspace.yaml                 # Root workspace metadata, shared headers, and auth
├── environments/                  # Environment variable definitions
│   ├── local.yaml                 # Public environment variables (committed)
│   ├── production.yaml
│   └── globals.yaml               # Shared global variables (optional)
├── collections/                   # Root collections directory
│   ├── health-check.yaml          # Root-level request
│   └── auth/                      # Collection / Folder
│       ├── _folder.yaml           # Folder metadata (name, order, headers, auth)
│       ├── login.yaml             # Request definition
│       └── refresh-token.yaml
└── .local/                        # Local runtime state & secrets (STRICTLY GITIGNORED)
    ├── state.yaml
    └── secrets/
        ├── local.yaml             # Secret values for local environment
        └── globals.yaml
```

## Workspace Metadata File (`workspace.yaml`)

The root `workspace.yaml` defines workspace-level metadata, shared headers, and default auth (`#[serde(deny_unknown_fields)]`):

```yaml
version: 1
name: My API Workspace
headers:
  - name: X-Client
    value: zest
    enabled: true
auth:
  type: none
```

When scaffolding a workspace tracked in Git, include `.local/` and `*.loc` in its `.gitignore`.

- `version`: Schema version (integer, default `1`).
- `name`: Workspace display name.
- `headers`: Optional headers inherited by all collections and requests.
- `auth`: Optional workspace auth. Omitting it loads `type: inherit`, which adds no authentication at the workspace level.

---

## Folder Metadata File (`_folder.yaml`)

Every directory inside `collections/` can contain a `_folder.yaml` defining folder-level properties:

```yaml
name: Users & Accounts
order:
  - get-profile
  - update-profile
  - change-password
headers:
  - name: X-App-Version
    value: '2.0.0'
    enabled: true
auth:
  type: inherit
```

- `name`: Display name of the folder in the sidebar.
- `order`: List of request file stems without the YAML extension. Zest appends unlisted requests alphabetically.
- `headers`: Headers inherited by all child requests.
- `auth`: Shared auth (default `type: inherit`).

---

## Environment Files (`environments/*.yaml`)

Variables can be interpolated in URLs, headers, params, and bodies using `{{variable_name}}`.

```yaml
# environments/development.yaml
variables:
  - name: base_url
    value: https://dev-api.example.com
    secret: false
    enabled: true
  - name: api_key
    secret: true           # Store the value in .local/secrets/development.yaml
    enabled: true
```

Use the same `variables` shape for shared values in `environments/globals.yaml`. Allow the user to populate secret values locally in Zest.
