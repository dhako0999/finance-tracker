mod commands;
mod db;
mod models;

use anyhow::Result;
use clap::{Parser, Subcommand};

const DB_PATH: &str = "finance.db";

#[derive(Parser)]
#[command(
    name = "finance-tracker",
    version = "0.1.0",
    about = "A personal finance tracker powered by Rust + SQLite"
)]

struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    ///Add a transaction (use negative amounts for expenses)
    Add {
        ///Amount in dollars, e.g. 1500 (income) or -42.50 (expense)
        #[arg(short, long)]
        amount: f64,

        ///Category, e.g. "Food", "Rent", "Salary"
        #[arg(short, long)]
        category: String,

        ///Optional note describing the transaction
        #[arg(short, long, default_value = "")]
        note: String,

        ///Date in YYYY-MM-DD format
        #[arg(short, long)]
        date: String,
    },

    /// List all transactions
    List,

    ///Delete a transaction by its ID
    Delete {
        /// The ID of the transaction to remove
        #[arg(short, long)]
        id: i64,
    },

    /// Show an income/expense summary for a month (YYYY-MM)
    Summary {
        /// Month to summarize, e.g. 2026-03
        #[arg(short, long)]
        month: String,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let conn = db::open(DB_PATH)?;

    match cli.command {
        Commands::Add { amount, category, note, date } => {
            commands::add(&conn, amount, &category, &note, &date)?;
        }

        Commands::List => {
            commands::list(&conn)?;
        }

        Commands::Delete { id } => {
            commands::delete(&conn, id)?;
        }

        Commands::Summary { month } => {
            commands::summary(&conn, month.as_str())?;
        }
    }

    Ok(())
}