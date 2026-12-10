use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, TcpListener};

use crate::auth_error::AuthError;
use crate::callback::Callback;

/// Twitch only accepts the exact redirect registered for the app, so the port cannot vary.
pub const CALLBACK_PORT: u16 = 47123;
const PATH: &str = "/callback";
/// Implicit flows put the token in the URL fragment, which browsers never send; this page
/// re-requests the same path with the fragment as the query string.
const FRAGMENT_PAGE: &str = "<!doctype html><script>\
    location.replace(location.pathname + '?' + location.hash.slice(1))</script>";
const DONE_PAGE: &str = "<!doctype html><title>Rollive</title><p>Rollive ✓</p>\
    <script>window.close()</script>";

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

    /// Serves requests until one carries a code or token whose `state` matches.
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
            let callback = Callback::from_target(target);
            let page = if callback.is_some() {
                DONE_PAGE
            } else {
                FRAGMENT_PAGE
            };
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\n\
                 Content-Length: {}\r\nConnection: close\r\n\r\n{page}",
                page.len()
            )?;
            match callback {
                Some(callback) if callback.state == state => return Ok(callback),
                Some(_) => return Err(AuthError::Denied),
                None => {}
            }
        }
    }
}
