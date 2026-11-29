//! Executes bounded HTTP requests over the shared stream transport.
//!
//! [`HttpTransport`] connects to validated endpoints, writes encoded requests, and feeds response
//! bytes to the incremental parser. Endpoint syntax, request validation, and size/time limits are
//! defined by the adjacent HTTP contract modules; this implementation provides the I/O bridge and
//! does not implement application-specific retry or authentication policy.

use super::{
    parser::{parse, Source},
    transport, HttpEndpoint, HttpError, HttpLimits, HttpRequest, HttpResponse,
};
use crate::transport::{
    StreamLimits, StreamReceive, StreamSend, StreamTransport, TransportControl,
};

/// Stateless bounded HTTP/HTTPS executor with one owned connection per request.
/// Execution waits on nonblocking I/O with the caller's single absolute deadline.
/// No redirect, retry, pooling, DNS, proxy lookup or decompression is performed.
/// HTTPS content requires Content-Length or chunked framing: portable native TLS
/// EOF does not prove authenticated shutdown. Plain HTTP permits close framing.
#[derive(Debug, Default)]
pub struct HttpTransport;

impl HttpTransport {
    /// Sends one validated request and returns only a complete framed response.
    /// Non-success HTTP status codes are returned as response data for host policy.
    /// HTTPS always verifies the endpoint's matching Host/certificate identity.
    ///
    /// # Errors
    /// Rejects budget violations or disabled TLS before connecting; reports socket,
    /// TLS, cancellation, deadline, framing, coding and premature EOF failures with
    /// redacted counters. The owned connection is released on every outcome. Failed
    /// requests can have remote effects; no retry or rollback is inferred.
    pub fn execute(
        &self,
        endpoint: &HttpEndpoint,
        request: &HttpRequest,
        limits: HttpLimits,
        control: &TransportControl,
    ) -> Result<HttpResponse, HttpError> {
        control.remaining().map_err(transport)?;
        #[cfg(not(feature = "transport-tls"))]
        if endpoint.tls.is_some() {
            return Err(super::disabled_tls());
        }
        let head = request.encode_head(endpoint, limits)?;
        let stream_limits = StreamLimits::new(8192, head.len().max(request.body.len()).max(1))
            .map_err(transport)?;
        let mut stream =
            StreamTransport::connect(endpoint.peer, stream_limits, endpoint.tls.as_ref(), control)
                .map_err(transport)?;
        let mut sent = 0;
        send(&mut stream, &head, control, &mut sent)?;
        if !request.body.is_empty() {
            send(&mut stream, &request.body, control, &mut sent)?;
        }
        parse(
            &mut Network(&mut stream, endpoint.tls.is_some()),
            request.method,
            limits,
            control,
        )
        .map_err(|mut error| {
            error.sent = sent;
            error
        })
    }
}

fn send(
    stream: &mut StreamTransport,
    bytes: &[u8],
    control: &TransportControl,
    sent: &mut usize,
) -> Result<(), HttpError> {
    stream.begin_send(bytes, control).map_err(|error| {
        let mut error = transport(error);
        error.sent = *sent;
        error
    })?;
    loop {
        match stream.poll_send() {
            Ok(StreamSend::Complete(count)) => {
                *sent += count;
                return Ok(());
            }
            Ok(StreamSend::Pending) => {
                // poll_send owns and checks the original budget. Waiting here must
                // preserve its confirmed prefix if cancellation arrives meanwhile.
                if control.wait().is_err() {
                    continue;
                }
            }
            Err(error) => {
                let mut failure = transport(error);
                failure.sent = *sent + error.transferred();
                return Err(failure);
            }
        }
    }
}

struct Network<'a>(&'a mut StreamTransport, bool);
impl Source for Network<'_> {
    fn requires_body_framing(&self) -> bool {
        self.1
    }

    fn read(&mut self, output: &mut [u8], control: &TransportControl) -> Result<usize, HttpError> {
        loop {
            match self
                .0
                .try_receive_max(output, output.len(), control)
                .map_err(transport)?
            {
                StreamReceive::Data(count) => return Ok(count),
                StreamReceive::Eof => return Ok(0),
                StreamReceive::Pending => control.wait().map_err(transport)?,
            }
        }
    }
}
