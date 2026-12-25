//! One message out and its reply back, over the daemon's socket.

use std::{
    io::{Read, Write},
    os::unix::net::UnixStream,
};

use crate::{
    Error, Result,
    error::libvirt_error,
    protocol::{HEADER_LEN, MESSAGE_MAX, NET_CALL, NET_REPLY, STATUS_ERROR, STATUS_OK, VERSION},
    xdr::{Decoder, Encoder},
};

pub(crate) struct Stream {
    pub(crate) socket: UnixStream,
    pub(crate) serial: u32,
    /// Set when a call died halfway, so the next one fails at once instead
    /// of reading the rest of the last one's reply as its own.
    pub(crate) broken: bool,
}

impl Stream {
    pub(crate) fn call(&mut self, program: u32, procedure: i32, body: &[u8]) -> Result<Vec<u8>> {
        self.serial = self.serial.wrapping_add(1);
        let serial = self.serial;

        let mut message = Encoder::default();
        message
            .u32(u32::try_from(4 + HEADER_LEN + body.len()).map_err(too_long)?)
            .u32(program)
            .u32(VERSION)
            .i32(procedure)
            .u32(NET_CALL)
            .u32(serial)
            .u32(STATUS_OK);
        let mut message = message.finish();
        if message.len() - 4 + body.len() > MESSAGE_MAX {
            return Err(too_long(()));
        }
        message.extend_from_slice(body);
        self.socket.write_all(&message)?;

        loop {
            let packet = self.read_packet()?;
            let mut header = Decoder::new(&packet);
            let (prog, vers, proc, kind, reply_serial, status) = (
                header.u32()?,
                header.u32()?,
                header.i32()?,
                header.u32()?,
                header.u32()?,
                header.u32()?,
            );
            // Anything that is not the reply to this call, such as a
            // keepalive or an event nobody asked for, is not for it.
            if kind != NET_REPLY || reply_serial != serial || prog != program || proc != procedure {
                continue;
            }
            if vers != VERSION {
                return Err(Error::Protocol(format!("protocol version {vers}")));
            }
            return match status {
                STATUS_OK => Ok(header.rest().to_vec()),
                STATUS_ERROR => Err(libvirt_error(&mut header)),
                other => Err(Error::Protocol(format!("reply status {other}"))),
            };
        }
    }

    /// The next message, without its length word.
    fn read_packet(&mut self) -> Result<Vec<u8>> {
        let mut length = [0; 4];
        self.socket.read_exact(&mut length)?;
        let length = u32::from_be_bytes(length) as usize;
        // The length counts its own word.
        if !(4 + HEADER_LEN..=4 + MESSAGE_MAX).contains(&length) {
            return Err(Error::Protocol(format!("a message of {length} bytes")));
        }
        let mut packet = vec![0; length - 4];
        self.socket.read_exact(&mut packet)?;
        Ok(packet)
    }
}

fn too_long<E>(_: E) -> Error {
    Error::Protocol("a call larger than libvirt takes".into())
}
