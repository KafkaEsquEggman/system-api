use clap::Parser;
use std::net::SocketAddr;
use std::path::PathBuf;

#[derive(Debug, Parser)]
pub struct Config {
    #[arg(long, env = "DEMO")]
    pub demo: bool,

    #[arg(long, env = "ADDR", default_value("127.0.0.1:8080"))]
    pub addr: SocketAddr,

    #[arg(long, env = "STATIC_DIR", default_value("../frontend/dist"))]
    pub static_dir: PathBuf,
}
