//! Adapts the crate's bounded stream and datagram transports to the SDK I/O traits.
//!
//! These implementations let an [`AdapterBuilder`](super::AdapterBuilder) compose a venue processor
//! with reusable socket transports while preserving the transport state, receive, send, and
//! cancellation contracts. Protocol parsing remains in the processor; this module owns only the
//! transport-side bridge.

use super::{AdapterReceive, AdapterTransport, SdkError, SdkErrorKind};
use crate::transport::{
    DatagramReceive, DatagramSend, DatagramState, DatagramTransport, StreamReceive, StreamSend,
    StreamState, StreamTransport, TransportControl,
};
use std::net::SocketAddr;

impl AdapterTransport for StreamTransport {
    fn receive_capacity(&self) -> usize {
        self.limits().receive()
    }
    fn is_open(&self) -> bool {
        self.state() == StreamState::Open && self.pending_bytes() == 0
    }
    fn receive(
        &mut self,
        output: &mut [u8],
        control: &TransportControl,
    ) -> Result<AdapterReceive, SdkError> {
        Ok(match self.try_receive(output, control)? {
            StreamReceive::Data(bytes) => AdapterReceive::Stream(bytes),
            StreamReceive::Pending => AdapterReceive::Pending,
            StreamReceive::Eof => AdapterReceive::Eof,
        })
    }
    fn send(
        &mut self,
        bytes: &[u8],
        destination: Option<SocketAddr>,
        control: &TransportControl,
    ) -> Result<(), SdkError> {
        if destination.is_some() {
            return Err(SdkError::new(SdkErrorKind::InvalidInput));
        }
        self.begin_send(bytes, control)?;
        loop {
            match self.poll_send()? {
                StreamSend::Complete(_) => return Ok(()),
                // The next poll reports cancellation/deadline with its confirmed prefix.
                StreamSend::Pending => {
                    let _ = control.wait();
                }
            }
        }
    }
    fn close(&mut self) {
        StreamTransport::close(self);
    }
}

impl AdapterTransport for DatagramTransport {
    fn receive_capacity(&self) -> usize {
        self.config().max_datagram()
    }
    fn is_open(&self) -> bool {
        self.state() == DatagramState::Bound
    }
    fn receive(
        &mut self,
        output: &mut [u8],
        control: &TransportControl,
    ) -> Result<AdapterReceive, SdkError> {
        Ok(match self.try_receive(output, control)? {
            DatagramReceive::Pending => AdapterReceive::Pending,
            DatagramReceive::Data { bytes, source } => AdapterReceive::Datagram { bytes, source },
            DatagramReceive::Oversized { .. } => {
                return Err(SdkError::new(SdkErrorKind::InputLost))
            }
        })
    }
    fn send(
        &mut self,
        bytes: &[u8],
        destination: Option<SocketAddr>,
        control: &TransportControl,
    ) -> Result<(), SdkError> {
        let destination = destination.ok_or_else(|| SdkError::new(SdkErrorKind::InvalidInput))?;
        loop {
            match self.try_send_to(bytes, destination, control)? {
                DatagramSend::Sent(_) => return Ok(()),
                DatagramSend::Pending => control.wait()?,
            }
        }
    }
    fn close(&mut self) {
        DatagramTransport::close(self);
    }
}
