# 🛡️ Rust DNS AdBlocker

A simple DNS server written in **Rust** that blocks requests to ad/tracker domains and forwards all other queries to a real upstream DNS (e.g. Google DNS `8.8.8.8`).

---

## 🚀 Features
- 📌 Reads blocked domains from `blocklist.txt`
- ⛔ Returns `0.0.0.0` for unwanted domains (ads, trackers, etc.)
- 🔄 Forwards all other queries to an upstream DNS (default: `8.8.8.8`)
- 📝 Logs every query (domain, status, client IP) into `dns_logs.txt`
- ⚡ Asynchronous & fast (built with [Tokio](https://tokio.rs/))

---

## 📂 Project Structure
```
.
├── src/
│   └── main.rs          # main server code
├── blocklist.txt        # list of blocked domains
├── dns_logs.txt         # query logs (created at runtime)
└── Cargo.toml           # dependencies and project config
```

---

## ▶️ How to Run
1. Clone the repository:
   ```bash
   git clone https://github.com/yourusername/rust-dns-adblocker.git
   cd rust-dns-adblocker
   ```

2. Add some domains to `blocklist.txt`, for example:
   ```
   ads.google.com
   ad.doubleclick.net
   ads.yahoo.com
   ```

3. Start the server:
   ```bash
   cargo run
   ```

   By default, the DNS server will run on `0.0.0.0:8053`.

---

## 🌍 Usage
1. Go to your **network settings** and set the DNS server to `127.0.0.1` with port `8053`.
2. Try opening a blocked domain (e.g. `ads.google.com`) → it will resolve to `0.0.0.0`.
3. Non-blocked domains will be resolved normally through Google DNS.

---

## 📝 Example Logs (`dns_logs.txt`)
```
ads.google.com - BLOCKED (127.0.0.1:58542)
rust-lang.org - ALLOWED (127.0.0.1:58543)
ads.yahoo.com - BLOCKED (192.168.1.10:34321)
```

---

## ⚙️ Tech Stack
- **Rust**
- [Tokio](https://tokio.rs/) for async networking
- [trust-dns-proto](https://docs.rs/trust-dns-proto) for DNS message handling

---

## 💡 Ideas for Future Improvements
- Add support for `AAAA` (IPv6) records
- Config file (`config.toml`) for port, upstream DNS, and blocklist path
- Web dashboard for monitoring queries
- Domain wildcard matching (`*.ads.com`)

---

## 📜 License
MIT License. Feel free to use, modify, and share.
