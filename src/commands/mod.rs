use anyhow::{bail, Result};
use chrono::NaiveDate;
use rusqlite::Connection;
use tabled::{Table, settings::Style};

use crate::{db, models::NewTransaction};

/// Adds a transaction to the database
pub fn add(conn: &Connection, amount: f64, category: &str, note: &str, date: &str) -> Result<()> {
    let parsed_date = NaiveDate::parse_from_str(date, "%Y-%m-%d")
    .map_err(|_| anyhow::anyhow!("Invalid date '{}'. Expected date format YYYY-MM-DD", date))?;

    let t = NewTransaction {
        amount,
        category: category.to_string(),
        note: note.to_string(),
        date: parsed_date,
    };

    let id = db::insert_transaction(conn, &t)?;
    println!("✅ Transaction #{} added successfully.", id);
    Ok(())
}

///Lists all transactions in a formatted table

pub fn list(conn: &Connection) -> Result<()> {
    let transactions = db::list_transactions(conn)?;

    if transactions.is_empty() {
        println!("No transactions found. Add one with `add`");
        return Ok(())
    }

    let table = Table::new(&transactions).with(Style::rounded()).to_string();
    println!("{}", table);
    Ok(())
}

///Deletes a transaction by ID.
pub fn delete(conn: &Connection, id: i64) -> Result<()> {
    if db::delete_transaction(conn, id)? {
        println!("Transaction #{} deleted.", id);
    } else {
        bail!("No transaction found with ID {}.", id);
    }

    Ok(())
}

/// Prints a monthly summary report for a given month (YYYY-MM)

pub fn summary(conn: &Connection, month: &str) -> Result<()> {
    if month.len() != 7 || !month.contains('-') {
        bail!("Invalid month '{}', Expected format: YYYY-MM", month);
    }

    let rows = db::monthly_summary(conn, month)?;
    if rows.is_empty() {
        println!("No transactions found for {}.", month);
        return Ok(());
        
    }

    let income: f64 = rows.iter().filter(|r| r.total > 0.0).map(|r| r.total).sum();
    let expenses: f64 = rows.iter().filter(|r| r.total < 0.0).map(|r| r.total).sum();

    let net = income + expenses;

    println!("\n📊  Summary for {}\n", month);
    println!("{}", Table::new(&rows).with(Style::rounded()));
    println!("\n Income: ${:.2}", income);
    println!(" Expenses: ${:.2}", expenses.abs());
    println!(" Net: ${:.2}", net);

    if net >= 0.0 {
        println!("You're in the green this month");
    } else {
        println!("You spent more than you earned");
    }

    Ok(())
}