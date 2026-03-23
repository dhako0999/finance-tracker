use chrono::NaiveDate;
use serde::{ Deserialize, Serialize };
use tabled::Tabled;

///Represents a single financial transaction
#[derive(Debug, Serialize, Deserialize, Tabled)]
pub struct Transaction {
    pub id: i64,
    pub amount: f64,
    pub category: String,
    pub note: String,
    pub date: String,
}


///Used when inserting a new transaction

#[derive(Debug, Serialize, Deserialize)]
pub struct NewTransaction {
    pub amount: f64,
    pub category: String,
    pub note: String,
    pub date: NaiveDate
}

///A summary row for monthly reports

#[derive(Debug, Tabled)]
pub struct CategorySummary {
    pub category: String,
    pub total: f64,
    pub count: i64,
}