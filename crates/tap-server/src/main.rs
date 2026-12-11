use clap::Parser;
use std::net::SocketAddr;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

#[derive(Parser, Debug)]
#[command(name = "tap-server", about = "The Answer Protocol (TAP) MUD Server")]
struct Args {
    #[arg(long, default_value = "127.0.0.1")]
    host: String,

    #[arg(long, default_value_t = 4242)]
    port: u16,

    #[arg(long, default_value = "world/world.yaml")]
    world: String,
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let args = Args::parse();
    let addr = format!("{}:{}", args.host, args.port);

    let listener = TcpListener::bind(&addr).await?;
    println!("Listening on {addr} (world: {})", args.world);

    loop {
        let (socket, peer_addr) = listener.accept().await?;
        println!("[+] Client connected: {peer_addr}");

        tokio::spawn(async move {
            if let Err(err) = handle_client(socket, peer_addr).await {
                eprintln!("[!] Connection error ({peer_addr}): {err}");
            }
            println!("[-] Client disconnected: {peer_addr}");
        });
    }
}

async fn handle_client(mut socket: TcpStream, peer_addr: SocketAddr) -> std::io::Result<()> {
    let (read_half, mut write_half) = socket.split();

    //hardcoded version
    write_half.write_all(b"OK hello proto=1\n").await?;

    let mut reader = BufReader::new(read_half);
    let mut line = String::new();

    loop {
        line.clear();
        let bytes_read = reader.read_line(&mut line).await?;

        if bytes_read == 0 {
            break;
        }

        let trimmed = line.trim_end_matches(['\r', '\n']);
        println!("[{peer_addr}] -> {trimmed}");

        if trimmed.eq_ignore_ascii_case("QUIT") {
            write_half.write_all(b"OK bye\n").await?;
            break;
        }

        write_half.write_all(b"OK received\n").await?;
    }

    Ok(())
}
