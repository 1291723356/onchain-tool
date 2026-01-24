//! WebSocket 处理

use actix::{Actor, ActorContext, AsyncContext, Handler, Message, StreamHandler};
use actix_web::{web, Error, HttpRequest, HttpResponse};
use actix_web_actors::ws;
use common::WsMessage;
use std::time::{Duration, Instant};
use tokio::sync::broadcast;
use tracing::{debug, info, warn};

/// WebSocket 心跳间隔
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(30);
/// 客户端超时时间
const CLIENT_TIMEOUT: Duration = Duration::from_secs(60);

/// WebSocket 连接 Actor
pub struct WsConnection {
    /// 最后心跳时间
    last_heartbeat: Instant,
    /// 信号接收器
    signal_rx: Option<broadcast::Receiver<WsMessage>>,
}

impl WsConnection {
    pub fn new(signal_rx: broadcast::Receiver<WsMessage>) -> Self {
        Self {
            last_heartbeat: Instant::now(),
            signal_rx: Some(signal_rx),
        }
    }

    /// 启动心跳检测
    fn start_heartbeat(&self, ctx: &mut ws::WebsocketContext<Self>) {
        ctx.run_interval(HEARTBEAT_INTERVAL, |act, ctx| {
            if Instant::now().duration_since(act.last_heartbeat) > CLIENT_TIMEOUT {
                warn!("WebSocket client timeout, disconnecting");
                ctx.stop();
                return;
            }
            ctx.ping(b"");
        });
    }

    /// 启动信号监听
    fn start_signal_listener(&mut self, ctx: &mut ws::WebsocketContext<Self>) {
        if let Some(mut rx) = self.signal_rx.take() {
            let addr = ctx.address();
            actix::spawn(async move {
                loop {
                    match rx.recv().await {
                        Ok(msg) => {
                            addr.do_send(BroadcastMessage(msg));
                        }
                        Err(broadcast::error::RecvError::Lagged(n)) => {
                            warn!("WebSocket lagged {} messages", n);
                        }
                        Err(broadcast::error::RecvError::Closed) => {
                            break;
                        }
                    }
                }
            });
        }
    }
}

impl Actor for WsConnection {
    type Context = ws::WebsocketContext<Self>;

    fn started(&mut self, ctx: &mut Self::Context) {
        info!("WebSocket connection started");
        self.start_heartbeat(ctx);
        self.start_signal_listener(ctx);

        // 发送订阅确认
        let msg = WsMessage::Subscribed {
            channels: vec!["signals".to_string(), "prices".to_string()],
        };
        if let Ok(json) = serde_json::to_string(&msg) {
            ctx.text(json);
        }
    }

    fn stopped(&mut self, _ctx: &mut Self::Context) {
        info!("WebSocket connection stopped");
    }
}

/// 处理 WebSocket 消息
impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for WsConnection {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        match msg {
            Ok(ws::Message::Ping(msg)) => {
                self.last_heartbeat = Instant::now();
                ctx.pong(&msg);
            }
            Ok(ws::Message::Pong(_)) => {
                self.last_heartbeat = Instant::now();
            }
            Ok(ws::Message::Text(text)) => {
                debug!("Received text message: {}", text);
                // 处理客户端消息
                if let Ok(msg) = serde_json::from_str::<ClientMessage>(&text) {
                    match msg {
                        ClientMessage::Ping => {
                            let response = WsMessage::Pong;
                            if let Ok(json) = serde_json::to_string(&response) {
                                ctx.text(json);
                            }
                        }
                        ClientMessage::Subscribe { channels } => {
                            let response = WsMessage::Subscribed { channels };
                            if let Ok(json) = serde_json::to_string(&response) {
                                ctx.text(json);
                            }
                        }
                    }
                }
            }
            Ok(ws::Message::Binary(_)) => {
                warn!("Binary messages not supported");
            }
            Ok(ws::Message::Close(reason)) => {
                info!("WebSocket close requested: {:?}", reason);
                ctx.stop();
            }
            Err(e) => {
                warn!("WebSocket error: {}", e);
                ctx.stop();
            }
            _ => {}
        }
    }
}

/// 广播消息
#[derive(Message)]
#[rtype(result = "()")]
struct BroadcastMessage(WsMessage);

impl Handler<BroadcastMessage> for WsConnection {
    type Result = ();

    fn handle(&mut self, msg: BroadcastMessage, ctx: &mut Self::Context) {
        if let Ok(json) = serde_json::to_string(&msg.0) {
            ctx.text(json);
        }
    }
}

/// 客户端消息类型
#[derive(Debug, serde::Deserialize)]
#[serde(tag = "type")]
enum ClientMessage {
    Ping,
    Subscribe { channels: Vec<String> },
}

/// WebSocket 路由处理函数
pub async fn ws_handler(
    req: HttpRequest,
    stream: web::Payload,
    signal_rx: web::Data<broadcast::Sender<WsMessage>>,
) -> Result<HttpResponse, Error> {
    let rx = signal_rx.subscribe();
    let ws = WsConnection::new(rx);
    ws::start(ws, &req, stream)
}
