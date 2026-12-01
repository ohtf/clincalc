// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::time::Duration;

fn main() -> io::Result<()> {
    let timeout = Duration::from_secs(1);
    let mut socket = TcpStream::connect_timeout(&([127, 0, 0, 1], 8080).into(), timeout)?;
    socket.set_read_timeout(Some(timeout))?;
    socket.set_write_timeout(Some(timeout))?;
    socket.write_all(b"GET /healthz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")?;
    let mut status = [0; 13];
    socket.read_exact(&mut status)?;
    if &status == b"HTTP/1.1 200 " {
        Ok(())
    } else {
        Err(io::Error::other("health endpoint did not return 200"))
    }
}
