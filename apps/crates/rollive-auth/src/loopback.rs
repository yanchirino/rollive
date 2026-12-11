use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, TcpListener};

use crate::auth_error::AuthError;
use crate::callback::Callback;
use crate::sign_in_outcome::SignInOutcome;

/// Twitch only accepts the exact redirect registered for the app, so the port cannot vary.
pub const CALLBACK_PORT: u16 = 47123;
const PATH: &str = "/callback";
/// Implicit flows put the token in the URL fragment, which browsers never send; this page
/// re-requests the same path with the fragment as the query string.
const FRAGMENT_PAGE: &str = "<!doctype html><script>if (location.hash) \
    location.replace(location.pathname + '?' + location.hash.slice(1))</script>";

/// A one-shot local HTTP server that receives the OAuth redirect.
#[derive(Debug)]
pub struct Loopback {
    listener: TcpListener,
}

impl Loopback {
    pub fn bind(port: u16) -> Result<Self, AuthError> {
        Ok(Self {
            listener: TcpListener::bind((Ipv4Addr::LOCALHOST, port))?,
        })
    }

    pub fn redirect_uri(&self) -> Result<String, AuthError> {
        Ok(format!(
            "http://localhost:{}{PATH}",
            self.listener.local_addr()?.port()
        ))
    }

    /// Serves requests until the provider answers; only a matching `state` without error succeeds.
    pub fn wait(&self, state: &str) -> Result<Callback, AuthError> {
        loop {
            let (mut stream, _) = self.listener.accept()?;
            let mut reader = BufReader::new(&stream);
            let mut request_line = String::new();
            reader.read_line(&mut request_line)?;
            // Closing with unread headers makes the OS reset the connection before the reply.
            let mut header = String::new();
            while reader.read_line(&mut header)? > 2 {
                header.clear();
            }
            let target = request_line.split(' ').nth(1).unwrap_or_default();
            let Some(callback) = Callback::from_target(target) else {
                reply(&mut stream, FRAGMENT_PAGE)?;
                continue;
            };
            let outcome = if callback.error.is_none() && callback.state == state {
                SignInOutcome::Connected
            } else {
                SignInOutcome::Failed
            };
            reply(&mut stream, &outcome.page())?;
            return match outcome {
                SignInOutcome::Connected => Ok(callback),
                SignInOutcome::Failed => Err(AuthError::Denied),
            };
        }
    }
}

fn reply(stream: &mut impl Write, page: &str) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{page}",
        page.len()
    )
}
