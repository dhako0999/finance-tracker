use anyhow::{Context, Result};
use rusqlite::{Connection, params};
use crate::models::{CategorySummary, NewTransaction, Transaction};

///Opens (or creates) the SQLite database and ensures all tables exist.
pub fn open(path: &str) -> Result<Connection> {
    let conn = Connection::open(path)
    .with_context(|| format!("Failed to open database at '{}'", path))?;
    init_schema(&conn)?;
    Ok(conn)
}

///Creates tables even if they don't exist
fn init_schema(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS transactions (
           id    INTEGER PRIMARY KEY AUTOINCREMENT,
           amount REAL NOT NULL,
           category TEXT NOT NULL,
           note TEXT NOT NULL DEFAULT '',
           date TEXT NOT NULL
        );",
    )
    .context("Failed to initialize database schema")?;
    Ok(())
}

///Inserts a new transaction and returns the generated ID.
pub fn insert_transaction(conn: &Connection, t: &NewTransaction) -> Result<i64> {
    conn.execute(
        "INSERT INTO transactions (amount, category, note, date)
        VALUES (?1, ?2, ?3, ?4)",
        params![t.amount, t.category, t.note, t.date.to_string()],
    )
    .context("Failed to insert transaction")?;
    Ok(conn.last_insert_rowid())
}


///Returns all transactions, newest first.
pub fn list_transactions(conn: &Connection) -> Result<Vec<Transaction>> {
    let mut stmt = conn.prepare(
        "SELECT id, amount, category, note, date
         FROM transactions
         ORDER BY date DESC, id DESC
        "
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(Transaction {
            id:         row.get(0)?,
            amount:     row.get(1)?,
            category:   row.get(2)?,
            note:       row.get(3)?,
            date:       row.get(4)?,
        })
    })?;

    rows.collect::<Result<Vec<_>, _>>()
    .context("Failed to fetch transactions")
}


///Deletes a transaction by ID, Returns true if a row was deleted.
pub fn delete_transaction(conn: &Connection, id: i64) -> Result<bool> {
    let affected = conn
    .execute("DELETE FROM transactions WHERE id = ?1", params![id])
    .context("Failed to delete transaction")?;

    Ok(affected > 0)

}

///Returns per-category totals for a given YYYY-MM month string.

pub fn monthly_summary(conn: &Connection, month: &str) -> Result<Vec<CategorySummary>> {
    let mut stmt = conn.prepare(
        "SELECT category,
                ROUND(SUM(amount), 2) AS total,
                COUNT(*) AS count
         FROM transactions
         WHERE strftime('%Y-%m', date) = ?1
         GROUP BY category
         ORDER BY total ASC",
    )?;

    let rows = stmt.query_map(params![month], |row| {
        Ok(CategorySummary {
            category: row.get(0)?,
            total: row.get(1)?,
            count: row.get(2)?,
        })
    })?;

    rows.collect::<Result<Vec<_>, _>>().context("Failed to fetch monthly summary")
}

