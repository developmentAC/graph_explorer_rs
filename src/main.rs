mod analysis;
mod csv_loader;
mod database;
mod errors;
mod graph;
mod visualization;
mod web_server;

use anyhow::Result;
use clap::Parser;
use colored::Colorize;
use std::path::PathBuf;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// CSV file path to load
    #[arg(short, long)]
    csv_file: Option<PathBuf>,

    /// Port to run the web server on
    #[arg(short, long, default_value = "3000")]
    port: u16,

    /// Generate static files only (no server)
    #[arg(short, long)]
    static_only: bool,
}

// use colored::Colorize;

mod toml_extract; // Extract and print the version information according to the toml file

// Function to display the banner
fn show_banner() {
    let banner = String::from(
        "\n
\t 
\t ██████╗    ██████╗        ███╗    ██████╗    ██╗  ██╗   
\t██╔════╝    ██╔══██╗      ████╗    ██╔══██╗   ██║  ██║   
\t██║  ███╗   ██████╔╝     ██╔██╗    ██████╔╝   ███████║   
\t██║   ██║   ██╔══██╗    ██╔╝██╗    ██╔═══╝    ██╔══██║   
\t╚██████╔╝   ██║  ██║   ███████╗    ██║        ██║  ██║   
\t ╚═════╝    ╚═╝  ╚═╝   ╚══════╝    ╚═╝        ╚═╝  ╚═╝
\t 
\t███████╗   ██╗  ██╗   ██████╗    ██╗         ██████╗    ██████╗    ███████╗   ██████╗    
\t██╔════╝   ╚██╗██╔╝   ██╔══██╗   ██║        ██╔═══██╗   ██╔══██╗   ██╔════╝   ██╔══██╗   
\t█████╗      ╚███╔╝    ██████╔╝   ██║        ██║   ██║   ██████╔╝   █████╗     ██████╔╝   
\t██╔══╝      ██╔██╗    ██╔═══╝    ██║        ██║   ██║   ██╔══██╗   ██╔══╝     ██╔══██╗   
\t███████╗   ██╔╝ ██╗   ██║        ███████╗   ╚██████╔╝   ██║  ██║   ███████╗   ██║  ██║   
\t╚══════╝   ╚═╝  ╚═╝   ╚═╝        ╚══════╝    ╚═════╝    ╚═╝  ╚═╝   ╚══════╝   ╚═╝  ╚═╝   

",
    );

    // Print the banner in purple color
    toml_extract::colour_print(&banner, "cyan");
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    // Show the banner
    show_banner();

    // Display version information from the toml file
    toml_extract::main();

    // Print a startup message

    let msg = format!(
        "\t 🚀 {}",
        "Graph Explorer Starting...".bold().bright_yellow()
    );
    println!("{}", msg);
    // println!("\t 🚀 Graph Explorer Starting...");

    // Create static directory if it doesn't exist
    std::fs::create_dir_all("static")?;

    // Initialize visualization assets
    visualization::generate_static_files().await?;

    if args.static_only {
        println!("\t ✅ Static files generated in 'static/' directory");
        return Ok(());
    }

    // Start web server

    let msg = format!(
        "\t {}: {}\n",
        "🌐 Starting web server on port".bold().bright_cyan(),
        args.port.to_string().bold().bright_green()
    );
    println!("{}", msg);

    // println!("\t 🌐 Starting web server on port {}", args.port);
    web_server::start_server(args.port, args.csv_file).await?;

    Ok(())
}
