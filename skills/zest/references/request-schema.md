# Zest Request YAML

Zest rejects unrecognized top-level request fields during deserialization. Use the documented fields for nested objects and tagged variants as well.

## Field Order & Specification

Use plain YAML strings when possible. Quote values that start with `{{`, such as
`token: '{{auth_token}}'`, because YAML treats a leading `{` as the start of a
flow mapping. A value like `Bearer {{auth_token}}` can stay unquoted. Quote
numeric-looking values such as `'1'` when the field stores a string.

Use this field order to match Zest's YAML output. The loader accepts fields in any order.

1. `name` (string, required)
2. `method` (required string: `GET` | `POST` | `PUT` | `DELETE` | `PATCH` | `HEAD` | `OPTIONS`)
3. `url` (string, required; supports interpolation like `{{base_url}}/api/v1/resource`)
4. `protocol` (optional string: `http` | `websocket` | `grpc` | `graphql` | `sse`, defaults to `http`, which Zest omits when saving)
5. `grpc` (object, optional; **only** when `protocol: grpc`)
6. `graphql` (object, optional; **only** when `protocol: graphql`)
7. `ws_message_format` (string: `text` | `json`, optional; defaults to `text` and is **omitted** when `text`; used when `protocol: websocket`)
8. `params` (array of KeyValuePair, optional)
9. `headers` (array of KeyValuePair, optional)
10. `auth` (optional tagged enum object, defaults to `type: inherit`)
11. `body` (optional tagged enum object, defaults to `type: none`)
12. `settings` (object, optional)
13. `script` (object, optional)
14. `examples` (array of saved response examples, optional)

## Protocols & Protocol-Specific Fields

- **HTTP (`http`, default):** Omit `protocol` to use the default HTTP transport.
- **WebSocket (`websocket`):**
  - Set `protocol: websocket`, `method: GET`, and a `ws://` or `wss://` URL.
  - Optional `ws_message_format` for outgoing messages in the composer: `text` (default, omit if `text`) or `json`.
  ```yaml
  protocol: websocket
  ws_message_format: json
  ```
- **gRPC (`grpc`):**
  - Set `protocol: grpc`, `method: POST`, and a `grpc://` or `grpcs://` (or `http://`/`https://`) URL.
  - Include the `grpc` payload object (`#[serde(deny_unknown_fields)]`):
    - `proto_path` (optional string): Path to a `.proto` file. Omit when using Server Reflection.
    - `use_reflection` (boolean, default `true`): Fetch schema via gRPC Server Reflection.
    - `service` (string): Fully-qualified service name (e.g. `helloworld.Greeter`).
    - `method` (string): RPC method name within `service` (e.g. `SayHello`).
    - `message_json` (string): Request message as raw JSON string.
  ```yaml
  protocol: grpc
  grpc:
    use_reflection: true
    service: helloworld.Greeter
    method: SayHello
    message_json: '{"name": "Zest"}'
  ```
- **GraphQL (`graphql`):**
  - Set `protocol: graphql` and `method: POST`.
  - Include the `graphql` payload object (`#[serde(deny_unknown_fields)]`):
    - `query` (string): GraphQL query or mutation document.
    - `variables` (string, optional/default `""`): Variables as a raw JSON object string. Empty string means no variables.
    - `operation_name` (optional string): Operation name when the document defines multiple operations.
  ```yaml
  protocol: graphql
  graphql:
    query: |
      query GetCountry($code: ID!) {
        country(code: $code) {
          name
          capital
        }
      }
    variables: '{"code": "VN"}'
    operation_name: GetCountry
  ```
- **Server-Sent Events (`sse`):**
  - Set `protocol: sse` (uses HTTP transport; typically `method: GET` or `POST`, with optional `params`, `headers`, `auth`, `body`).
  ```yaml
  protocol: sse
  ```

## KeyValuePair Lists

Headers, query parameters, and URL-encoded form parameters use the same list item fields. Zest writes `name` and also accepts `key` when reading YAML.

```yaml
headers:
  - name: Content-Type
    value: application/json
    enabled: true            # Optional, defaults to true
    description: Media type  # Optional
```

## Auth Types
Auth is a tagged object using `type`:
- **Inherit from parent folder/workspace**:
  ```yaml
  auth:
    type: inherit
  ```
- **No Auth**:
  ```yaml
  auth:
    type: none
  ```
- **Bearer Token**:
  ```yaml
  auth:
    type: bearer
    token: '{{auth_token}}'
  ```
- **Basic Auth**:
  ```yaml
  auth:
    type: basic
    username: '{{api_user}}'
    password: '{{api_password}}'
  ```
- **API Key**:
  ```yaml
  auth:
    type: apikey         # 'api_key' is also accepted
    key: X-API-Key
    value: '{{api_key}}'
    add_to: header       # "header" or "query" (default: "header")
  ```

## Request Body Types
Body is a tagged object using `type`:
- **None**:
  ```yaml
  body:
    type: none
  ```
- **JSON**:
  ```yaml
  body:
    type: json
    content: '{"email": "{{user_email}}", "password": "{{user_password}}"}'
  ```
- **Form URL Encoded**:
  ```yaml
  body:
    type: form
    params:
      - name: grant_type
        value: password
        enabled: true
      - name: username
        value: '{{username}}'
        enabled: true
  ```
- **Multipart Form**:
  ```yaml
  body:
    type: multipart
    items:
      - name: description
        value: Profile photo
        enabled: true
        is_file: false
      - name: avatar
        value: /path/to/avatar.png
        enabled: true
        is_file: true
        file_path: /path/to/avatar.png
  ```
- **Raw**:
  ```yaml
  body:
    type: raw
    content: raw payload
    content_type: text/plain # default: "text/plain"
  ```
- **Binary**:
  ```yaml
  body:
    type: binary
    file_path: /path/to/archive.zip
  ```

## Request Settings
```yaml
settings:
  timeout_ms: 30000        # default: 30000 (30 seconds)
  follow_redirects: true   # default: true
  validate_tls: true       # default: true
```

## Script Config (Pre-Request & Post-Response)
Pre-request scripts run before transmission; post-response scripts run after response arrival. Evaluated in a QuickJS sandbox.
```yaml
script:
  pre_request: |
    // Generate timestamp or dynamic data
    z.environment.set("request_timestamp", Date.now().toString());
  post_response: |
    z.test("Response contains a token", function () {
      z.assert(z.response.status === 200, "Expected HTTP 200 OK");
      const body = z.response.json();
      z.assert(typeof body?.token === "string" && body.token.length > 0, "Expected a token");
      z.environment.set("auth_token", body.token);
    });
```

## Saved Examples
Each saved response requires `name` and `status`. `headers` and `body` are optional. Store `body` as text, including for JSON responses.

```yaml
examples:
  - name: Successful Login
    status: 200
    headers:
      - name: Content-Type
        value: application/json
        enabled: true
    body: '{"status":"ok","token":"jwt-token-xyz"}'
```
