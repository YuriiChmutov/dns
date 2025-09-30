use std::collections::HashSet;
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, Write};
use std::net::SocketAddr;
use tokio::net::UdpSocket;
use tokio::net::lookup_host;
use trust_dns_proto::op::{Message, MessageType, OpCode, ResponseCode};
use trust_dns_proto::rr::{Name, RData, Record};
use trust_dns_proto::serialize::binary::{BinDecoder, BinEncodable, BinEncoder};

// Load a blocklist from file
fn load_blocklist(path: &str) -> io::Result<HashSet<String>> {
    let file = File::open(path)?;
    let mut set = HashSet::new();
    for line in io::BufReader::new(file).lines() {
        let domain = line?.trim().to_string();
        if !domain.is_empty() {
            set.insert(domain);
        }
    }
    Ok(set)
}

// Parse domain name from DNS-request
fn parse_qname(buf: &[u8]) -> String {
    let mut pos = 12;
    let mut labels = Vec::new();
    while pos < buf.len() {
        let len = buf[pos] as usize;
        if len == 0 {
            break;
        }
        pos += 1;
        let label = &buf[pos..pos + len];
        labels.push(String::from_utf8_lossy(label).to_string());
        pos += len;
    }
    labels.join(".")
}

// Generates "fake" response (for example, redirect to 0.0.0.0)
fn make_block_response(id: u16, domain: &str) -> Vec<u8> {
    let mut msg = Message::new();
    msg.set_id(id);
    msg.set_message_type(MessageType::Response);
    msg.set_op_code(OpCode::Query);
    msg.set_response_code(ResponseCode::NoError);

    let name = Name::from_ascii(domain).unwrap();
    let record = Record::from_rdata(name.clone(), 60, RData::A("0.0.0.0".parse().unwrap()));
    msg.add_answer(record);

    let mut bytes = Vec::new();
    let mut encoder = BinEncoder::new(&mut bytes);
    msg.emit(&mut encoder).unwrap();
    bytes
}

// Logging into the file
fn log_request(domain: &str, blocked: bool, client: &SocketAddr) {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("dns_logs.txt")
        .unwrap();

    let status = if blocked { "BLOCKED" } else { "ALLOWED" };
    writeln!(file, "{} - {} ({})", domain, status, client).unwrap();
}

#[tokio::main]
async fn main() -> io::Result<()> {
    let sock = UdpSocket::bind("0.0.0.0:8053").await?;
    let block_list = load_blocklist("src/blocklist.txt")?;
    let upstream: SocketAddr = lookup_host("8.8.8.8:53").await?.next().unwrap();

    println!("DNS server started on 0.0.0.0:8053");

    let mut buf = [0; 512];
    loop {
        let (len, addr) = sock.recv_from(&mut buf).await?;
        let id = ((buf[0] as u16) << 8) | (buf[1] as u16);
        let domain = parse_qname(&buf[..len]);

        let blocked = block_list.contains(&domain);
        log_request(&domain, blocked, &addr);

        if blocked {
            let resp = make_block_response(id, &domain);
            sock.send_to(&resp, addr).await?;
        } else {
            // Proxying the request to upstream DNS (8.8.8.8)
            let upstream_sock = UdpSocket::bind("0.0.0.0:0").await?;
            upstream_sock.send_to(&buf[..len], upstream).await?;
            let mut upstream_buf = [0; 512];
            let (ulen, _) = upstream_sock.recv_from(&mut upstream_buf).await?;
            sock.send_to(&upstream_buf[..ulen], addr).await?;
        }
    }
}
