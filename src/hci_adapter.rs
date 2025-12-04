use std::io;
use crate::hci_socket::HciSocket;

pub struct HciAdapter {
    socket: HciSocket,
    verbose: bool,
}

impl HciAdapter {
    pub fn new(device_name: Option<&str>, verbose: bool) -> io::Result<Self> {
        let socket = HciSocket::open(device_name)?;
        Ok(Self { socket, verbose })
    }

    pub fn send_raw(&mut self, data: &[u8]) -> io::Result<()> {
        let fd = self.socket.get_fd();
        let rs = unsafe {
            libc::write(fd, data.as_ptr() as *const _, data.len())
        };
        if rs < 0 {
            return Err(io::Error::last_os_error());
        }

        if self.verbose {
            println!("[HCI_ADAPTER]    Sent {} bytes", rs);
        }
        Ok(())
    }

    pub fn recv_raw(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let fd = self.socket.get_fd();
        let rs = unsafe {
            libc::read(fd, buf.as_mut_ptr() as *mut _, buf.len())
        };
        if rs < 0 {
            return Err(io::Error::last_os_error());
        }

        if self.verbose {
            println!("[HCI_ADAPTER]    Received {} bytes", rs);
        }
        Ok(rs as usize)
    }
}