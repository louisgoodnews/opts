//! opentrack UDP head-pose receiver (ISS-045, M-0166, decision 0079).
//!
//! Uses `std::net::UdpSocket` (non-blocking, zero new dependencies). Decodes the standard 48-byte
//! opentrack datagram of six little-endian `f64` values: `[x, y, z, yaw, pitch, roll]` where
//! translations are in centimetres and angles are in degrees.

use std::io;
use std::net::{SocketAddr, UdpSocket};

use super::device::{HeadPoseError, HeadPoseSource};
use super::pose::HeadPose;

/// Default localhost port used by opentrack's UDP output protocol.
pub const DEFAULT_OPENTRACK_PORT: u16 = 4242;

/// Exact byte length of one opentrack UDP packet (`6 × f64`).
pub const OPENTRACK_PACKET_LEN: usize = 48;

/// Decodes one 48-byte opentrack UDP datagram into a [`HeadPose`].
///
/// Translations are converted from centimetres to metres; angles from degrees to radians.
/// Returns `None` when the buffer is shorter than 48 bytes or contains non-finite values.
#[must_use]
pub fn decode_opentrack_packet(bytes: &[u8]) -> Option<HeadPose> {
    if bytes.len() < OPENTRACK_PACKET_LEN {
        return None;
    }
    let read_f64 = |idx: usize| -> f64 {
        let start = idx * 8;
        let arr: [u8; 8] = bytes[start..start + 8].try_into().expect("8-byte slice");
        f64::from_le_bytes(arr)
    };
    let pose = HeadPose {
        x: (read_f64(0) / 100.0) as f32,
        y: (read_f64(1) / 100.0) as f32,
        z: (read_f64(2) / 100.0) as f32,
        yaw: read_f64(3).to_radians() as f32,
        pitch: read_f64(4).to_radians() as f32,
        roll: read_f64(5).to_radians() as f32,
    };
    pose.is_finite().then_some(pose)
}

/// Non-blocking UDP [`HeadPoseSource`] listening for opentrack datagrams.
pub struct OpentrackUdpSource {
    socket: UdpSocket,
}

impl OpentrackUdpSource {
    /// Binds a non-blocking UDP socket to `addr`.
    ///
    /// # Errors
    /// Returns the I/O error if binding or setting non-blocking mode fails.
    pub fn bind(addr: SocketAddr) -> io::Result<Self> {
        let socket = UdpSocket::bind(addr)?;
        socket.set_nonblocking(true)?;
        Ok(Self { socket })
    }

    /// Returns the local address the socket is bound to.
    ///
    /// # Errors
    /// Returns the I/O error if the socket address cannot be queried.
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }
}

impl HeadPoseSource for OpentrackUdpSource {
    fn name(&self) -> &'static str {
        "opentrack-udp"
    }

    fn poll(&mut self) -> Result<Option<HeadPose>, HeadPoseError> {
        let mut buf = [0_u8; 128];
        let mut latest = None;
        loop {
            match self.socket.recv(&mut buf) {
                Ok(n) => {
                    if let Some(pose) = decode_opentrack_packet(&buf[..n]) {
                        latest = Some(pose);
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(HeadPoseError::Device(e.to_string())),
            }
        }
        Ok(latest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode(values: [f64; 6]) -> [u8; OPENTRACK_PACKET_LEN] {
        let mut buf = [0_u8; OPENTRACK_PACKET_LEN];
        for (i, v) in values.iter().enumerate() {
            buf[i * 8..i * 8 + 8].copy_from_slice(&v.to_le_bytes());
        }
        buf
    }

    #[test]
    fn decodes_valid_packet_and_rejects_short_or_nan() {
        assert!(decode_opentrack_packet(&[0_u8; 16]).is_none());
        let nan_pkt = encode([f64::NAN, 0.0, 0.0, 0.0, 0.0, 0.0]);
        assert!(decode_opentrack_packet(&nan_pkt).is_none());

        let pkt = encode([10.0, -5.0, 20.0, 30.0, -15.0, 5.0]);
        let pose = decode_opentrack_packet(&pkt).expect("valid pose");
        assert!((pose.x - 0.10).abs() < 1e-5);
        assert!((pose.y + 0.05).abs() < 1e-5);
        assert!((pose.z - 0.20).abs() < 1e-5);
        assert!((pose.yaw - 30.0_f32.to_radians()).abs() < 1e-5);
    }

    #[test]
    fn udp_source_drains_queue_and_returns_newest_pose() {
        let mut src = OpentrackUdpSource::bind("127.0.0.1:0".parse().unwrap()).expect("bind");
        let addr = src.local_addr().expect("addr");
        assert_eq!(src.poll().expect("empty"), None);

        let sender = UdpSocket::bind("127.0.0.1:0").expect("sender");
        sender
            .send_to(&encode([0.0, 0.0, 0.0, 10.0, 0.0, 0.0]), addr)
            .expect("send 1");
        sender
            .send_to(&encode([0.0, 0.0, 0.0, 25.0, 0.0, 0.0]), addr)
            .expect("send 2");
        let pose = src.poll().expect("poll").expect("pose");
        assert!((pose.yaw - 25.0_f32.to_radians()).abs() < 1e-5);
    }
}
