//! CQG WebSocket transport abstraction and bounded worker-backed implementation.
//!
//! [`CqgTransport`] separates session logic from the socket implementation, and the included mock
//! transport supports deterministic tests. The production transport moves protobuf frames between
//! the adapter and a worker while bounding queued messages; CQG login, subscription, and
//! market-data meaning remain owned by the session and mapper modules.

use std::collections::VecDeque;
use std::sync::mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError};
use std::thread::{self, JoinHandle};

use super::proto::{encode_inbound_for_test, is_ping_outbound_frame, CqgInbound};
use crate::{
    AdapterError, AdapterResult, BinaryWebSocket, INBOUND_QUEUE_CAPACITY, OUTBOUND_QUEUE_CAPACITY,
};

/// Transport boundary used by the CQG session and adapter.
pub trait CqgTransport: Send + std::fmt::Debug {
    fn connect(&mut self) -> AdapterResult<()>;
    fn send_frame(&mut self, frame: Vec<u8>) -> AdapterResult<()>;
    fn recv_next_frame(&mut self) -> AdapterResult<Option<Vec<u8>>>;
    fn is_connected(&self) -> bool;
    fn inject_test_frame(&mut self, _frame: Vec<u8>) {}
    fn force_disconnect(&mut self) {}
}

/// In-memory CQG transport used by tests and deterministic simulations.
#[derive(Debug, Default)]
pub struct MockTransport {
    connected: bool,
    pub sent_frames: Vec<Vec<u8>>,
    recv_frames: VecDeque<Vec<u8>>,
}

impl CqgTransport for MockTransport {
    fn connect(&mut self) -> AdapterResult<()> {
        self.connected = true;
        Ok(())
    }

    fn send_frame(&mut self, frame: Vec<u8>) -> AdapterResult<()> {
        self.sent_frames.push(frame);
        Ok(())
    }

    fn recv_next_frame(&mut self) -> AdapterResult<Option<Vec<u8>>> {
        Ok(self.recv_frames.pop_front())
    }

    fn is_connected(&self) -> bool {
        self.connected
    }

    fn inject_test_frame(&mut self, frame: Vec<u8>) {
        self.recv_frames.push_back(frame);
    }

    fn force_disconnect(&mut self) {
        self.connected = false;
    }
}

/// TCP-backed WebSocket/protobuf transport for CQG sessions.
#[derive(Debug)]
pub struct WsProtobufTransport {
    endpoint: String,
    connected: bool,
    websocket: Option<BinaryWebSocket>,
    outbound_tx: Option<SyncSender<Vec<u8>>>,
    inbound_rx: Option<Receiver<Vec<u8>>>,
    simulation_worker: Option<JoinHandle<()>>,
}

impl WsProtobufTransport {
    /// Creates a transport for the supplied CQG endpoint.
    pub fn new(endpoint: String) -> Self {
        Self {
            endpoint,
            connected: false,
            websocket: None,
            outbound_tx: None,
            inbound_rx: None,
            simulation_worker: None,
        }
    }

    fn connect_simulated(&mut self) {
        let (out_tx, out_rx) = mpsc::sync_channel::<Vec<u8>>(OUTBOUND_QUEUE_CAPACITY);
        let (in_tx, in_rx) = mpsc::sync_channel::<Vec<u8>>(INBOUND_QUEUE_CAPACITY);

        let worker = thread::spawn(move || {
            while let Ok(payload) = out_rx.recv() {
                if is_ping_outbound_frame(&payload)
                    && in_tx
                        .try_send(encode_inbound_for_test(&CqgInbound::Heartbeat))
                        .is_err()
                {
                    break;
                }
            }
        });

        self.outbound_tx = Some(out_tx);
        self.inbound_rx = Some(in_rx);
        self.simulation_worker = Some(worker);
        self.connected = true;
    }

    fn connect_live(&mut self) -> AdapterResult<()> {
        let mut websocket = BinaryWebSocket::new(self.endpoint.clone());
        websocket.connect("cqg")?;
        self.websocket = Some(websocket);
        self.connected = true;
        Ok(())
    }

    fn stop(&mut self) {
        self.connected = false;
        self.websocket.take();
        self.outbound_tx.take();
        self.inbound_rx.take();
        if let Some(worker) = self.simulation_worker.take() {
            let _ = worker.join();
        }
    }
}

impl CqgTransport for WsProtobufTransport {
    fn connect(&mut self) -> AdapterResult<()> {
        self.stop();
        if !self.endpoint.starts_with("wss://") && !self.endpoint.starts_with("ws://") {
            return Err(AdapterError::NotConfigured(
                "ws transport requires ws:// or wss:// endpoint",
            ));
        }

        // Live mode is opt-in to keep CI/tests deterministic and offline-safe.
        if std::env::var("OF_ENABLE_LIVE_WS").ok().as_deref() == Some("1") {
            self.connect_live()
        } else {
            self.connect_simulated();
            Ok(())
        }
    }

    fn send_frame(&mut self, frame: Vec<u8>) -> AdapterResult<()> {
        if !self.is_connected() {
            return Err(AdapterError::Disconnected);
        }
        if let Some(websocket) = &mut self.websocket {
            return websocket.send_binary("cqg", frame);
        }
        match &self.outbound_tx {
            Some(tx) => tx.try_send(frame).map_err(|error| match error {
                TrySendError::Full(_) => {
                    AdapterError::Other("CQG simulated outbound queue is full".to_string())
                }
                TrySendError::Disconnected(_) => AdapterError::Disconnected,
            }),
            None => Err(AdapterError::Disconnected),
        }
    }

    fn recv_next_frame(&mut self) -> AdapterResult<Option<Vec<u8>>> {
        if !self.is_connected() {
            return Err(AdapterError::Disconnected);
        }

        if let Some(websocket) = &mut self.websocket {
            return match websocket.recv_binary() {
                Ok(message) => Ok(message),
                Err(error) => {
                    self.connected = false;
                    Err(error)
                }
            };
        }

        match &self.inbound_rx {
            Some(rx) => match rx.try_recv() {
                Ok(frame) => Ok(Some(frame)),
                Err(TryRecvError::Empty) => Ok(None),
                Err(TryRecvError::Disconnected) => {
                    self.connected = false;
                    Err(AdapterError::Disconnected)
                }
            },
            None => Err(AdapterError::Disconnected),
        }
    }

    fn is_connected(&self) -> bool {
        self.websocket
            .as_ref()
            .map_or(self.connected, BinaryWebSocket::is_connected)
    }

    fn force_disconnect(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::time::{Duration, Instant};
    use tungstenite::{accept, Message};

    #[test]
    fn live_cqg_transport_uses_binary_websocket_messages() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = format!("ws://{}/feed", listener.local_addr().unwrap());
        let (received_tx, received_rx) = mpsc::sync_channel(1);
        let server = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut socket = accept(stream).unwrap();
            let request = socket.read().unwrap();
            assert_eq!(request, Message::binary(b"protobuf-request".to_vec()));
            socket
                .send(Message::binary(b"protobuf-response".to_vec()))
                .unwrap();
            received_tx.send(()).unwrap();
            let _ = socket.read();
        });

        let mut transport = WsProtobufTransport::new(endpoint);
        transport.connect_live().unwrap();
        transport.send_frame(b"protobuf-request".to_vec()).unwrap();
        received_rx
            .recv_timeout(Duration::from_secs(1))
            .expect("server receives the protobuf request and writes the response");
        let deadline = Instant::now() + Duration::from_secs(3);
        let response = loop {
            match transport.recv_next_frame() {
                Ok(Some(response)) => break response,
                Ok(None) if Instant::now() < deadline => {
                    thread::sleep(Duration::from_millis(1));
                }
                result => panic!("unexpected CQG websocket result: {result:?}"),
            }
        };
        assert_eq!(response, b"protobuf-response");
        drop(transport);
        server.join().unwrap();
    }
}
