use super::*;
use zest_core::grpc::DescriptorPool;

#[test]
fn test_auto_selection_single_service_single_method() {
    let summary = GrpcSchemaSummary {
        pool: DescriptorPool::default(),
        services: vec![(
            "helloworld.Greeter".to_string(),
            vec![GrpcMethodInfo {
                name: "SayHello".to_string(),
                is_client_streaming: false,
                is_server_streaming: false,
            }],
        )],
    };
    assert_eq!(
        auto_selection(&summary),
        Some(("helloworld.Greeter".to_string(), "SayHello".to_string()))
    );
}

#[test]
fn test_auto_selection_rejects_ambiguous_schemas() {
    let two_methods = GrpcSchemaSummary {
        pool: DescriptorPool::default(),
        services: vec![(
            "svc.S".to_string(),
            vec![
                GrpcMethodInfo {
                    name: "A".to_string(),
                    is_client_streaming: false,
                    is_server_streaming: false,
                },
                GrpcMethodInfo {
                    name: "B".to_string(),
                    is_client_streaming: false,
                    is_server_streaming: false,
                },
            ],
        )],
    };
    assert_eq!(auto_selection(&two_methods), None);

    let two_services = GrpcSchemaSummary {
        pool: DescriptorPool::default(),
        services: vec![
            (
                "svc.A".to_string(),
                vec![GrpcMethodInfo {
                    name: "M".to_string(),
                    is_client_streaming: false,
                    is_server_streaming: false,
                }],
            ),
            (
                "svc.B".to_string(),
                vec![GrpcMethodInfo {
                    name: "M".to_string(),
                    is_client_streaming: false,
                    is_server_streaming: false,
                }],
            ),
        ],
    };
    assert_eq!(auto_selection(&two_services), None);

    assert_eq!(auto_selection(&GrpcSchemaSummary::default()), None);
}

#[test]
fn test_grpc_frame_log_survives_and_caps() {
    let engine = GrpcEngine::new();
    for i in 0..(MAX_GRPC_LOG_FRAMES + 50) {
        engine.register_frame(
            "r1",
            TransportFrame {
                id: 0,
                timestamp_ms: 0,
                direction: FrameDirection::Inbound,
                kind: FrameKind::Text,
                payload: format!("m{i}").into_bytes(),
                label: None,
            },
        );
    }
    let frames = engine.snapshot_frames("r1").unwrap();
    assert_eq!(frames.len(), MAX_GRPC_LOG_FRAMES);
    assert_eq!(frames[0].payload, b"m50".to_vec(), "oldest frames dropped");

    // Per-request isolation.
    assert!(engine.snapshot_frames("r2").is_none());

    engine.register_last_call(
        "r1",
        GrpcCallSummary {
            status_code: 0,
            status_message: None,
            headers: Vec::new(),
            duration_ms: 5,
        },
    );
    assert_eq!(engine.snapshot_last_call("r1").unwrap().duration_ms, 5);
}

fn schema_fixture(dir: &std::path::Path, package: &str) -> std::path::PathBuf {
    let path = dir.join(format!("{package}.proto"));
    std::fs::write(
        &path,
        format!(
            r#"syntax = "proto3";
package {package};
message Ping {{}}
service Health {{ rpc Check(Ping) returns (Ping); }}"#
        ),
    )
    .unwrap();
    path
}

async fn serve_schema(pool: DescriptorPool) -> std::net::SocketAddr {
    use tonic::codegen::tokio_stream;
    use tonic::transport::Server;

    let reflection = tonic_reflection::server::Builder::configure()
        .register_encoded_file_descriptor_set(&pool.encode_to_vec())
        .build_v1alpha()
        .unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let incoming = tokio_stream::wrappers::TcpListenerStream::new(listener);
    tokio::spawn(async move {
        Server::builder()
            .add_service(reflection)
            .serve_with_incoming(incoming)
            .await
            .unwrap();
    });
    address
}

#[test]
fn fetch_schema_uses_the_resolved_endpoint_as_the_cache_key() {
    use zest_core::models::{EnvironmentVariable, HttpMethod, Protocol};

    let engine = GrpcEngine::new();
    let dir = tempfile::tempdir().unwrap();
    let mut item = RequestItem::new("ws", "Check Health", HttpMethod::Get, "{{endpoint}}");
    item.protocol = Protocol::Grpc;
    assert!(item.grpc_mut().use_reflection);

    engine.tokio_rt.block_on(async {
        for (package, service) in [("first", "first.Health"), ("second", "second.Health")] {
            let path = schema_fixture(dir.path(), package);
            let pool =
                zest_core::grpc::load_schema_from_proto_path(path.to_str().unwrap()).unwrap();
            let address = serve_schema(pool).await;
            let mut env = Environment::new(package);
            env.variables.push(EnvironmentVariable {
                key: "endpoint".into(),
                current_value: format!("grpc://{address}"),
                ..Default::default()
            });

            let schema = engine
                .fetch_schema(item.clone(), Arc::new(env))
                .await
                .unwrap()
                .unwrap();
            assert_eq!(schema.services[0].0, service);
        }

        let path = schema_fixture(dir.path(), "script");
        let pool = zest_core::grpc::load_schema_from_proto_path(path.to_str().unwrap()).unwrap();
        let address = serve_schema(pool).await;
        let mut scripted = item.clone();
        scripted.script = Some(zest_core::models::ScriptConfig {
            pre_request: Some(format!(
                "z.environment.set('endpoint', 'grpc://{address}');"
            )),
            post_response: None,
        });
        let schema = engine
            .fetch_schema(scripted, Arc::new(Environment::new("Script")))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(schema.services[0].0, "script.Health");

        let error = engine
            .fetch_schema(item, Arc::new(Environment::new("No endpoint")))
            .await
            .unwrap()
            .unwrap_err();
        assert_eq!(error, "Unresolved URL variables: endpoint");
    });
}

#[test]
fn fetch_schema_from_a_proto_does_not_resolve_the_request_url() {
    use zest_core::models::{HttpMethod, Protocol};

    let engine = GrpcEngine::new();
    let dir = tempfile::tempdir().unwrap();
    let path = schema_fixture(dir.path(), "local");
    let mut item = RequestItem::new("ws", "Local", HttpMethod::Get, "{{missing_endpoint}}");
    item.protocol = Protocol::Grpc;
    let grpc = item.grpc_mut();
    grpc.use_reflection = false;
    grpc.proto_path = Some(path.to_str().unwrap().into());

    let env = Arc::new(Environment::new("No endpoint"));
    let schema = engine
        .fetch_schema(item.clone(), env.clone())
        .blocking_recv()
        .unwrap()
        .unwrap();
    assert_eq!(schema.services[0].0, "local.Health");

    item.grpc_mut().proto_path = None;
    let error = engine
        .fetch_schema(item, env)
        .blocking_recv()
        .unwrap()
        .unwrap_err();
    assert_eq!(error, "Select a .proto file to load the schema");
}
