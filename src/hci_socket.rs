use std::io;
use std::mem;
use std::os::fd::RawFd;

use libc::{self, c_int, sa_family_t, sockaddr, AF_BLUETOOTH, SOCK_RAW};

const HCI_SOL:         c_int = 0;
const HCI_BTPROTO:     c_int = 1;
const HCI_FILTER_OPT:  c_int = 2;
const HCI_CHANNEL_RAW: u16   = 0;

#[repr(C)]
struct SockAddrHci {
    family: sa_family_t,
    dev_id: u16,
    channel: u16,
}

#[repr(C)]
struct HciFilter {
    type_mask: u32,
    event_mask: [u32; 2],
    opcode: u16,
}

pub struct HciSocket {
    fd: c_int,
    //dev_id: u16,
}

impl HciSocket {
    pub fn open(device_name: Option<&str>) -> io::Result<Self> {
        let dev_id = match device_name.and_then(parse_hci_name) {
            Some(id) => id,
            None => 0, // default: hci0
        };

        Self::open_by_id(dev_id)
    }

    fn open_by_id(dev_id: u16) -> io::Result<Self> {
        let fd = unsafe { libc::socket(AF_BLUETOOTH, SOCK_RAW, HCI_BTPROTO) };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }

        let addr = SockAddrHci {
            family: AF_BLUETOOTH as sa_family_t,
            dev_id,
            channel: HCI_CHANNEL_RAW,
        };

        let ret = unsafe {
            libc::bind(
                fd,
                &addr as *const SockAddrHci as *const sockaddr,
                mem::size_of::<SockAddrHci>() as libc::socklen_t,
            )
        };

        if ret < 0 {
            let err = io::Error::last_os_error();
            unsafe { libc::close(fd) };
            return Err(err);
        }

        let sock = HciSocket { fd/*, dev_id*/ };
        sock.set_hci_filter_all()?;

        Ok(sock)
    }

    pub fn get_fd(&self) -> RawFd {
        self.fd as RawFd
    }

    fn set_hci_filter_all(&self) -> io::Result<()> {
        let flt = build_hci_filter_all();

        let ret = unsafe {
            libc::setsockopt(
                self.fd,
                HCI_SOL,
                HCI_FILTER_OPT,
                &flt as *const _ as *const libc::c_void,
                mem::size_of::<HciFilter>() as libc::socklen_t,
            )
        };

        if ret < 0 {
            return Err(io::Error::last_os_error());
        }

        Ok(())
    }
}

impl Drop for HciSocket {
    fn drop(&mut self) {
        unsafe {
            libc::close(self.fd);
        }
    }
}

fn parse_hci_name(device_name: &str) -> Option<u16> {
    if let Some(rest) = device_name.strip_prefix("hci") {
        rest.parse::<u16>().ok()
    } else {
        None
    }
}

fn build_hci_filter_all() -> HciFilter {
    HciFilter {
        type_mask: u32::MAX,
        event_mask: [u32::MAX, u32::MAX],
        opcode: 0,
    }
}