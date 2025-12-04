// Consider expanding enum to other packet types
mod hci_packet_type {
    pub const EVENT:      u8 = 0x04;
}

// Consider expanding enum to other packet types
mod hci_packet_header_len {
    pub const EVENT:      u8 = 0x02;
}

// Consider expanding enum to other packet types
pub enum HciRawPacket<'a> {
    Event {
        event_code: u8,
        params: &'a [u8],
        raw: &'a [u8],
    },
}

pub struct HciParser {
    verbose: bool,
}

impl HciParser {
    pub fn new(verbose: bool) -> Self {
        HciParser { verbose }
    }

    pub fn parse_bytes_to_packet<'a>(&self, mut data: &'a [u8]) -> Vec<HciRawPacket<'a>> {
        let mut packets = Vec::new();

        while !data.is_empty() {
            if let Some((pkt, consumed)) = self.parse_raw_bytes(data) {
                packets.push(pkt);
                data = &data[consumed..];
            } else {
                break;
            }
        }

        packets
    }

    fn parse_raw_bytes<'a>(&self, data: &'a [u8]) -> Option<(HciRawPacket<'a>, usize)> {
        if data.is_empty() {
            if self.verbose {
                println!("[HCI_PARSER]     Empty data buffer");
            }
            return None;
        }

        let packet_type = data[0];
        let header_len = match packet_type {
            // Other packet types can be added here
            hci_packet_type::EVENT   => hci_packet_header_len::EVENT as usize,
            _ => {
                if self.verbose {
                    eprintln!("[HCI_PARSER]     Unknown packet type: 0x{:02x}", packet_type);
                }
                return None;
            }
        };

        if data.len() < 1 + header_len {
            return None;
        }

        match packet_type {
            // Other packet types can be added here
            hci_packet_type::EVENT => {
                let event_code = data[1];
                let param_len  = data[2] as usize;
                let total_len  = 1 + header_len + param_len;
                if data.len() < total_len {
                    return None;
                }

                let params_start = 1 + header_len;
                let params_end   = params_start + param_len;
                let params       = &data[params_start..params_end];
                let raw          = &data[..total_len];

                if self.verbose {
                    println!(
                        "[HCI_PARSER]     Parsed EVENT packet: event_code=0x{:02x}, params={:02x?}",
                        event_code, params
                    );
                }
                Some((HciRawPacket::Event { event_code, params, raw }, total_len))
            }

            _ => {
                if self.verbose {
                    println!("[HCI_PARSER]     Unknown packet type: 0x{:02x}", packet_type);
                }
                None
            }
        }
    }

}