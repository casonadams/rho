use super::*;
use rho_engine::engine::eval::mock::{MockEngineConfig, mock_engine};
use rho_engine::provider::adapter::{
    FinishReason, MockAdapter, ModelAdapter, ModelCompletionRequest, ModelEventStream, ModelStreamEvent,
};
use rho_harness_core::rpc::transport::JsonLinesReader;
use rho_test_support::TestDir;
use std::time::Duration;
use tokio::io::DuplexStream;

struct Client {
    reader: JsonLinesReader<BufReader<tokio::io::ReadHalf<DuplexStream>>>,
    writer: JsonLinesWriter<tokio::io::WriteHalf<DuplexStream>>,
}

impl Client {
    fn start(model: Arc<dyn ModelAdapter>) -> (Self, tokio::task::JoinHandle<Result<()>>) {
        let (client, server) = tokio::io::duplex(4096);
        let (input, output) = tokio::io::split(server);
        let task = tokio::spawn(async move {
            let dir = TestDir::new();
            serve(input, output, |params| {
                assert_eq!(params.cwd, std::env::current_dir().unwrap());
                let config = crate::config::Config {
                    auth_file: dir.join("auth.json"),
                    ..Default::default()
                };
                let engine = mock_engine(model.clone(), MockEngineConfig::new(&dir, config));
                std::future::ready(Ok(engine))
            })
            .await
        });
        let (reader, writer) = tokio::io::split(client);
        (
            Self {
                reader: JsonLinesReader::new(BufReader::new(reader)),
                writer: JsonLinesWriter::new(writer),
            },
            task,
        )
    }

    async fn send(&mut self, message: Value) {
        self.writer.write_message(&message).await.unwrap();
    }

    async fn recv(&mut self) -> Value {
        tokio::time::timeout(Duration::from_secs(1), self.reader.read_message())
            .await
            .unwrap()
            .unwrap()
            .unwrap()
    }

    async fn request(&mut self, id: Value, method: &str, params: Value) {
        self.send(json!({"jsonrpc":"2.0", "id":id, "method":method, "params":params}))
            .await;
    }

    async fn initialize(&mut self) {
        self.request(json!(1), "initialize", json!({"protocolVersion":2})).await;
        let response = self.recv().await;
        assert_eq!(response["id"], 1);
        assert_eq!(response["result"]["protocolVersion"], 1);
    }

    async fn new_session(&mut self, id: Value) -> Value {
        self.request(
            id.clone(),
            "session/new",
            json!({"cwd":std::env::current_dir().unwrap(),"mcpServers":[]}),
        )
        .await;
        let response = self.recv().await;
        assert_eq!(response["id"], id);
        let session = response["result"]["sessionId"].clone();
        assert!(session.as_str().is_some_and(|id| !id.is_empty()), "{response}");
        session
    }

    async fn prompt(&mut self, id: Value, session: &Value) {
        self.request(
            id,
            "session/prompt",
            json!({"sessionId":session,"prompt":[
                {"type":"text","text":"look at"}, {"type":"resource_link","name":"main.rs","uri":"file:///main.rs"}
            ]}),
        )
        .await;
    }
}

#[tokio::test]
async fn streams_updates_before_the_prompt_result() {
    let model = MockAdapter::new("mock", "mock");
    model.add_turn(vec![
        Ok(ModelStreamEvent::Reasoning("private".into())),
        Ok(ModelStreamEvent::Text("Hello".into())),
        Ok(ModelStreamEvent::Text(" world".into())),
        Ok(ModelStreamEvent::Finish(FinishReason::Length)),
    ]);
    let (mut client, task) = Client::start(Arc::new(model.clone()));
    client.initialize().await;
    let session = client.new_session(json!("new")).await;
    client.prompt(json!("prompt"), &session).await;
    let mut text = String::new();
    loop {
        let message = client.recv().await;
        if message["id"] == "prompt" {
            assert_eq!(message["result"]["stopReason"], "max_tokens");
            break;
        }
        assert_eq!(message["method"], "session/update");
        assert_eq!(message["params"]["sessionId"], session);
        assert_eq!(message["params"]["update"]["sessionUpdate"], "agent_message_chunk");
        text.push_str(message["params"]["update"]["content"]["text"].as_str().unwrap());
    }
    assert!(text.starts_with("Hello world"), "{text:?}");
    assert!(!text.contains("private"));
    assert!(format!("{:?}", model.requests()).contains("file:///main.rs"));
    drop(client);
    task.await.unwrap().unwrap();
}

#[derive(Debug, Default)]
struct StalledModel(tokio::sync::Notify);

#[async_trait::async_trait]
impl ModelAdapter for StalledModel {
    fn model_name(&self) -> &str {
        "stalled"
    }
    fn provider_name(&self) -> &str {
        "mock"
    }
    async fn stream(&self, _: ModelCompletionRequest) -> Result<ModelEventStream> {
        self.0.notify_one();
        Ok(Box::pin(futures::stream::pending()))
    }
}

#[tokio::test]
async fn cancel_completes_only_the_addressed_prompt() {
    let model = Arc::new(StalledModel::default());
    let (mut client, task) = Client::start(model.clone());
    client.initialize().await;
    let first = client.new_session(json!(2)).await;
    let second = client.new_session(json!(3)).await;
    assert_ne!(first, second);
    client.prompt(json!(4), &first).await;
    tokio::time::timeout(Duration::from_secs(1), model.0.notified())
        .await
        .unwrap();
    client.prompt(json!(5), &second).await;
    tokio::time::timeout(Duration::from_secs(1), model.0.notified())
        .await
        .unwrap();
    for (request_id, session) in [(5, second), (4, first)] {
        client
            .send(json!({"jsonrpc":"2.0","method":"session/cancel","params":{"sessionId":session}}))
            .await;
        let response = loop {
            let message = client.recv().await;
            if message.get("id").is_some() {
                break message;
            }
        };
        assert_eq!(response["id"], request_id);
        assert_eq!(response["result"]["stopReason"], "cancelled");
    }
    drop(client);
    task.await.unwrap().unwrap();
}

#[test]
fn tool_updates_keep_the_id_of_the_matching_call() {
    use rho_harness_core::presentation::{Presenter, types::ToolLine};

    let (tx, mut rx) = mpsc::unbounded_channel();
    let presenter = AcpPresenter::new("session".into(), tx);
    let first = json!({"path": "a.rs"});
    let second = json!({"path": "b.rs"});
    presenter.start_tool_run("read", &first);
    presenter.start_tool_run("read", &second);
    presenter.finish_tool_line(ToolLine::new("read", second).with_output("file contents"));
    presenter.finish_tool_line(ToolLine::new("read", first).failed());

    let first_start = rx.try_recv().unwrap();
    let second_start = rx.try_recv().unwrap();
    let completed = rx.try_recv().unwrap();
    let failed = rx.try_recv().unwrap();
    let first_id = &first_start["params"]["update"]["toolCallId"];
    let second_id = &second_start["params"]["update"]["toolCallId"];
    assert_ne!(first_id, second_id);
    assert_eq!(&completed["params"]["update"]["toolCallId"], second_id);
    assert_eq!(completed["params"]["update"]["status"], "completed");
    assert_eq!(
        completed["params"]["update"]["content"][0]["content"]["text"],
        "file contents"
    );
    assert_eq!(&failed["params"]["update"]["toolCallId"], first_id);
    assert_eq!(failed["params"]["update"]["status"], "failed");
}

#[tokio::test]
async fn reports_protocol_errors_without_closing_the_connection() {
    let (mut client, task) = Client::start(Arc::new(MockAdapter::default()));
    client.send(json!({"id": 1, "method":"initialize"})).await;
    assert_eq!(client.recv().await["error"]["code"], -32600);
    client.request(json!(2), "session/new", json!({})).await;
    assert_eq!(client.recv().await["error"]["code"], -32602);
    client.initialize().await;
    client.request(json!(3), "session/load", json!({})).await;
    assert_eq!(client.recv().await["error"]["code"], -32601);
    client
        .request(
            json!(4),
            "session/prompt",
            json!({"sessionId":"unknown","prompt":[{"type":"text","text":"hello"}]}),
        )
        .await;
    assert_eq!(client.recv().await["error"]["code"], -32602);
    drop(client);
    task.await.unwrap().unwrap();
}
