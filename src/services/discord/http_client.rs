// lightweight https get and chunked transfer decoder

// imports for native tls tcp connections
use native_tls::TlsConnector;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

// https client helpers

// fn httpsGet(host: &str, path: &str, auth_bot_token: Option<&str>) -> Option<Vec<u8>>
// └── sends a minimal http/1.1 get request over tls with a 3s timeout and returns the 200 body
pub fn httpsGet(host: &str, path: &str, auth_bot_token: Option<&str>) -> Option<Vec<u8>> {
    // resolve host on port 443
    let socket_address = (host, 443).to_socket_addrs().ok()?.next()?;

    // open a tcp socket with short 3s timeouts so discord metadata never stalls startup
    let timeout = Duration::from_secs(3);
    let tcp_stream = TcpStream::connect_timeout(&socket_address, timeout).ok()?;
    let _ = tcp_stream.set_read_timeout(Some(timeout));
    let _ = tcp_stream.set_write_timeout(Some(timeout));

    // perform the tls handshake
    let tls_connector = TlsConnector::new().ok()?;
    let mut tls_stream = tls_connector.connect(host, tcp_stream).ok()?;

    // include bot authorization header only when calling authenticated discord endpoints
    let auth_header = match auth_bot_token {
        Some(token) => format!("Authorization: Bot {token}\r\n"),
        None => String::new(),
    };

    // format and send the http/1.1 get request
    let http_request = format!(
        "GET {path} HTTP/1.1\r\n\
         Host: {host}\r\n\
         {auth_header}\
         User-Agent: TahucchiDashboard/0.1\r\n\
         Accept: */*\r\n\
         Connection: close\r\n\r\n"
    );
    tls_stream.write_all(http_request.as_bytes()).ok()?;

    // read the full response until the server closes the socket
    let mut raw_response = Vec::new();
    let _ = tls_stream.read_to_end(&mut raw_response);

    // parse status code and unwrap chunked encoding when present
    parseHttpBody(&raw_response)
}

// fn parseHttpBody(raw_response: &[u8]) -> Option<Vec<u8>>
// └── extracts the response body only for http 200 replies, decoding chunked transfer if needed
pub fn parseHttpBody(raw_response: &[u8]) -> Option<Vec<u8>> {
    // split headers from body at the first blank line
    let header_separator = raw_response
        .windows(4)
        .position(|window| window == b"\r\n\r\n")?;
    let header_text = std::str::from_utf8(&raw_response[..header_separator]).ok()?;
    let status_line = header_text.lines().next()?;

    // ignore non-200 responses cleanly
    if !status_line.contains(" 200 ") {
        return None;
    }

    // decode chunked transfer encoding when header specifies it
    let raw_body = &raw_response[header_separator + 4..];
    let is_chunked = header_text
        .to_ascii_lowercase()
        .contains("transfer-encoding: chunked");
    if is_chunked {
        Some(decodeChunked(raw_body))
    } else {
        Some(raw_body.to_vec())
    }
}

// fn decodeChunked(mut data: &[u8]) -> Vec<u8>
// └── decodes http/1.1 chunked transfer-encoded bytes into one contiguous buffer
pub fn decodeChunked(mut data: &[u8]) -> Vec<u8> {
    let mut decoded_output = Vec::new();

    loop {
        // read the hex chunk length up to the next crlf
        let Some(crlf_index) = data.windows(2).position(|window| window == b"\r\n") else {
            break;
        };
        let Ok(size_text) = std::str::from_utf8(&data[..crlf_index]) else {
            break;
        };
        let hex_length_text = size_text.split(';').next().unwrap_or("").trim();
        let Ok(chunk_length) = usize::from_str_radix(hex_length_text, 16) else {
            break;
        };

        // advance past the length line
        data = &data[crlf_index + 2..];
        // length 0 marks the terminating chunk
        if chunk_length == 0 || data.len() < chunk_length {
            break;
        }

        // copy chunk payload and skip trailing crlf
        decoded_output.extend_from_slice(&data[..chunk_length]);
        data = &data[chunk_length..];
        if data.starts_with(b"\r\n") {
            data = &data[2..];
        }
    }

    decoded_output
}

// temporary compatibility alias while callers migrate
pub use decodeChunked as decode_chunked;
