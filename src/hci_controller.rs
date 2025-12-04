use std::io;
use std::time::Instant;
use std::time::Duration;
use crate::hci_parser::HciParser;
use crate::hci_adapter::HciAdapter;

const HCI_PACKET_TYPE_COMMAND:     u8 = 0x01;
const OGF_HOST_CTL:                u8 = 0x03;
const OGF_LE_CTL:                  u8 = 0x08;
const OCF_RESET:                  u16 = 0x0003;
const OCF_LE_SET_SCAN_PARAMETERS: u16 = 0x000B;
const OCF_LE_SET_SCAN_ENABLE:     u16 = 0x000C;

const SCAN_INTERVAL:    u16 = 0x00A0; // 100ms
const SCAN_TYPE_ACTIVE: u8  = 0x01;
const SCAN_ADDR_PUBLIC: u8  = 0x00;
const SCAN_FILTER_NONE: u8  = 0x00;

const LE_SCAN_ENABLE:        u8 = 0x01;
const LE_SCAN_DISABLE:       u8 = 0x00;
const LE_SCAN_FILTER_NO_DUP: u8 = 0x01;

pub struct HciController {
    adapter: HciAdapter,
    parser: HciParser,
    verbose: bool,
}

impl HciController {
    pub fn new(verbose: bool) -> io::Result<Self> {
        let adapter = HciAdapter::new(None, verbose)?;
        let parser = HciParser::new(verbose);
        Ok(Self { adapter, parser, verbose })
    }

    pub fn start_scanning(&mut self, dur_ms: u64) -> io::Result<()> {
        self.reset()?;
        self.set_scan_parameters()?;
        self.set_scan_enable(true)?;
        self.listen(dur_ms)?;
        self.set_scan_enable(false)?;
        Ok(())
    }

    fn reset(&mut self) -> io::Result<()> {
        HciController::send_hci_command(
            &mut self.adapter,
            OGF_HOST_CTL,
            OCF_RESET,
            &[],
            self.verbose,
        )
    }

    fn set_scan_parameters(&mut self) -> io::Result<()> {
        let intv = SCAN_INTERVAL.to_le_bytes();

        let params: [u8; 7] = [
            SCAN_TYPE_ACTIVE,
            intv[0],
            intv[1],
            intv[0],
            intv[1],
            SCAN_ADDR_PUBLIC,
            SCAN_FILTER_NONE,
        ];

        Self::send_hci_command(
            &mut self.adapter,
            OGF_LE_CTL,
            OCF_LE_SET_SCAN_PARAMETERS,
            &params,
            self.verbose,
        )
    }

    fn set_scan_enable(&mut self, enable: bool) -> io::Result<()> {
        let params: [u8; 2] = [
            if enable { 
                LE_SCAN_ENABLE
            } else { 
                LE_SCAN_DISABLE
            },
            LE_SCAN_FILTER_NO_DUP,
        ];

        Self::send_hci_command(
            &mut self.adapter,
            OGF_LE_CTL,
            OCF_LE_SET_SCAN_ENABLE,
            &params,
            self.verbose,
        )
    }

    fn send_hci_command(
        adapter: &mut HciAdapter,
        ogf: u8,
        ocf: u16,
        params: &[u8],
        verbose: bool,
    ) -> io::Result<()> {
        let opcode = make_opcode(ogf, ocf);
        let mut buf = Vec::with_capacity(4 + params.len());

        buf.push(HCI_PACKET_TYPE_COMMAND);
        buf.extend_from_slice(&opcode.to_le_bytes());
        buf.push(params.len() as u8);
        buf.extend_from_slice(params);

        if verbose {
            println!(
                "[HCI_CONTROLLER] Sending HCI command: opcode=0x{:04x}, params={:02x?}",
                opcode, params
            );
        }
        adapter.send_raw(&buf)?;
        if verbose {
            println!("[HCI_CONTROLLER] Command sent successfully");
        }

        Ok(())
    }

    fn listen(&mut self, dur_ms: u64) -> io::Result<()> {
        let mut buf = [0u8; 4096];
        let start = Instant::now();
        let timeout = Duration::from_millis(dur_ms);

        loop {
            if start.elapsed() >= timeout {
                if self.verbose {
                    println!("[HCI_CONTROLLER] Listen finished");
                }
                break;
            }

            let n = self.adapter.recv_raw(&mut buf)?;
            if n == 0 {
                continue;
            }

            let chunk = &buf[..n];
            let packets = self.parser.parse_bytes_to_packet(chunk);
            // Here you would decode the packets
            // And further process them as needed
        }

        Ok(())
    }

}

fn make_opcode(ogf: u8, ocf: u16) -> u16 {
    (ocf & 0x03FF) | ((ogf as u16) << 10)
}