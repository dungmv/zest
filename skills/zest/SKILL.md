---
name: zest
description: Create or edit API requests in the Zest desktop client's native YAML format. Use when asked to generate Zest HTTP, WebSocket, gRPC, GraphQL, or SSE requests from API docs, cURL, or examples, or to place them in a Zest workspace with collections and environment variables.
---

# Author requests for Zest

1. Find the target workspace by its `workspace.yaml`. Inspect the target collection and relevant workspace or folder metadata before editing so inherited headers, auth, and existing variable names are preserved. If the user did not provide a destination and there is no clear workspace, return the YAML and a suggested path.
2. Create or update one YAML file per request under `collections/`. Keep the display name in `name`. Derive filenames for new requests by transliterating the name to ASCII, lowercasing it, replacing non-alphanumeric runs with `-`, and trimming hyphens. Use `request` for an empty slug. Use `.yaml` and append `-2`, `-3`, and so on for occupied stems, including existing `.yml` files. Keep the existing path when editing a request.
3. Use the protocol and fields supported by [the request schema](references/request-schema.md). Keep parameters, headers, and body shapes from the source API contract. Reuse the workspace's variable names. If endpoint or auth details are missing, use clearly named placeholders and tell the user what to supply.
4. Check the YAML structure, the protocol's URL and payload, and any JSON embedded as text. Check that each interpolation token refers to a defined variable, a Zest dynamic variable such as `{{$guid}}`, or a placeholder you disclose. Report the files created or changed and any values the user needs to set. Send a request only if the user asks to execute it.

A minimal HTTP request uses three fields. Omit `protocol` for HTTP.

```yaml
name: List Users
method: GET
url: '{{base_url}}/v1/users'
```

Use `name` and `value` in lists such as `headers` and `params`. Quote strings that start with `{{` or look like numbers or booleans. Auth and bodies use a `type` tag. Omitting auth inherits it, while `auth: {type: none}` suppresses inherited auth. Keep credentials in variables and leave their values out of shared YAML, saved examples, and output. Zest manages `.local/` and `*.loc` runtime files.

Read [complete request examples](references/examples.md) for the protocol or body you need. Read [workspace files](references/workspace.md) when creating a workspace or adding folders, environments, or variables.
