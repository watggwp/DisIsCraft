pub mod version;
use std::{
    io::{self, Read, Write},
    net::{TcpStream, ToSocketAddrs},
    time::Duration,
};
fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "ข้อมูลแพ็กเก็ตไม่ถูกต้อง")
}
fn put(mut n: usize, b: &mut Vec<u8>) {
    while n >= 128 {
        b.push((n as u8) | 128);
        n >>= 7;
    }
    b.push(n as u8);
}
fn get(r: &mut impl Read) -> io::Result<usize> {
    let mut n = 0;
    for i in 0..5 {
        let mut b = [0];
        r.read_exact(&mut b)?;
        if i == 4 && b[0] > 7 {
            return Err(invalid());
        }
        n |= ((b[0] & 127) as usize) << (7 * i);
        if b[0] < 128 {
            return Ok(n);
        }
    }
    Err(invalid())
}
pub fn status(host: &str, port: u16) -> io::Result<String> {
    if host.is_empty() || host.len() > 255 || host.contains('\0') || port == 0 {
        return Err(invalid());
    }
    let timeout = Duration::from_secs(5);
    let mut stream = (host, port)
        .to_socket_addrs()?
        .find_map(|addr| TcpStream::connect_timeout(&addr, timeout).ok())
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotConnected, "เชื่อมต่อเซิร์ฟเวอร์ไม่ได้"))?;
    stream.set_read_timeout(Some(timeout))?;
    stream.set_write_timeout(Some(timeout))?;
    stream.write_all(&status_request(host, port))?;
    read_status(&mut stream)
}
fn status_request(host: &str, port: u16) -> Vec<u8> {
    let mut handshake = vec![0];
    put(version::PROTOCOL, &mut handshake);
    put(host.len(), &mut handshake);
    handshake.extend(host.as_bytes());
    handshake.extend(port.to_be_bytes());
    handshake.push(1);
    let mut frame = Vec::new();
    put(handshake.len(), &mut frame);
    frame.extend(handshake);
    frame.extend([1, 0]);
    frame
}
fn read_status(stream: &mut impl Read) -> io::Result<String> {
    let length = get(stream)?;
    if length > 524288 {
        return Err(invalid());
    }
    let mut frame = vec![0; length];
    stream.read_exact(&mut frame)?;
    let mut data = frame.as_slice();
    if get(&mut data)? != 0 || get(&mut data)? != data.len() {
        return Err(invalid());
    }
    String::from_utf8(data.to_vec()).map_err(|_| invalid())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn status_transcript() {
        assert_eq!(
            status_request("mc", 25565),
            [9, 0, 139, 6, 2, 109, 99, 99, 221, 1, 1, 0]
        );
        assert_eq!(
            read_status(&mut [4, 0, 2, 123, 125].as_slice()).unwrap(),
            "{}"
        );
        assert!(read_status(&mut [4, 0, 3, 123, 125].as_slice()).is_err());
    }
    #[test]
    fn varint_bounds() {
        let mut encoded = Vec::new();
        put(version::PROTOCOL, &mut encoded);
        assert_eq!(encoded, [0x8b, 6]);
        assert_eq!(get(&mut encoded.as_slice()).unwrap(), 779);
        assert!(get(&mut [255; 5].as_slice()).is_err());
        assert!(get(&mut [128].as_slice()).is_err());
    }
    #[test]
    fn local_status() {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let n = get(&mut s).unwrap();
            let mut frame = vec![0; n + 2];
            s.read_exact(&mut frame).unwrap();
            assert_eq!(&frame[n - 1..], &[1, 1, 0]);
            s.write_all(&[4, 0, 2, 123, 125]).unwrap();
        });
        assert_eq!(status("127.0.0.1", port).unwrap(), "{}");
        server.join().unwrap();
    }
}
