# Complete Zest Request Examples

## Example 1: Standard GET Request with Query Params
File: `collections/users/list-users.yaml`

```yaml
name: List Users
method: GET
url: '{{base_url}}/api/v1/users'
params:
  - name: page
    value: '1'
    enabled: true
  - name: limit
    value: '20'
    enabled: true
  - name: search
    value: john
    enabled: false
headers:
  - name: Accept
    value: application/json
    enabled: true
auth:
  type: bearer
  token: '{{auth_token}}'
```

## Example 2: POST Request with JSON Body, Script & Assertions
File: `collections/auth/login.yaml`

```yaml
name: Login
method: POST
url: '{{base_url}}/api/v1/auth/login'
headers:
  - name: Content-Type
    value: application/json
    enabled: true
auth:
  type: none
body:
  type: json
  content: |
    {
      "email": "{{user_email}}",
      "password": "{{user_password}}"
    }
settings:
  timeout_ms: 15000
  follow_redirects: true
  validate_tls: true
script:
  post_response: |
    z.test("Login returns a token", function () {
      z.assert(z.response.status === 200, "Login must return 200 OK");
      const body = z.response.json();
      z.assert(typeof body?.token === "string" && body.token.length > 0, "Expected a token");
      z.environment.set("auth_token", body.token);
    });
examples:
  - name: Success Response
    status: 200
    headers:
      - name: Content-Type
        value: application/json
        enabled: true
    body: '{"token": "sample-jwt-token-value"}'
```

## Example 3: WebSocket Request
File: `collections/realtime/echo-socket.yaml`

```yaml
name: Echo Socket
method: GET
url: wss://realtime.example.com/echo
protocol: websocket
ws_message_format: json
headers:
  - name: Origin
    value: https://example.com
    enabled: true
auth:
  type: inherit
```

## Example 4: gRPC Request (Server Reflection)
File: `collections/grpc/say-hello.yaml`

```yaml
name: Say Hello
method: POST
url: grpc://localhost:50051
protocol: grpc
grpc:
  use_reflection: true
  service: helloworld.Greeter
  method: SayHello
  message_json: '{"name": "Zest"}'
headers:
  - name: x-request-id
    value: '{{$guid}}'
    enabled: true
auth:
  type: inherit
```

*(For a local `.proto` file, set `use_reflection: false` and give its absolute path in `proto_path`, for example `proto_path: /path/to/protos/helloworld.proto`.)*

## Example 5: GraphQL Query with Variables
File: `collections/graphql/get-country.yaml`

```yaml
name: Get Country
method: POST
url: https://countries.example.com/graphql
protocol: graphql
graphql:
  query: |
    query GetCountry($code: ID!) {
      country(code: $code) {
        name
        capital
        currency
      }
    }
  variables: '{"code": "VN"}'
  operation_name: GetCountry
auth:
  type: none
```

## Example 6: Server-Sent Events (SSE) Stream
File: `collections/streaming/chat-completions-stream.yaml`

```yaml
name: Chat Completions Stream
method: POST
url: '{{base_url}}/v1/chat/completions'
protocol: sse
headers:
  - name: Content-Type
    value: application/json
    enabled: true
  - name: Accept
    value: text/event-stream
    enabled: true
auth:
  type: bearer
  token: '{{api_key}}'
body:
  type: json
  content: |
    {
      "model": "gpt-4o-mini",
      "stream": true,
      "messages": [
        { "role": "user", "content": "Hello!" }
      ]
    }
```
