use rusqlite::{Connection, Result};

fn main() {
    let conn = Connection::open("test.db");

    conn.execute(
        "CREATE TABLE IF NOT EXISTS user (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL
        )",
        [],
    );

    conn.execute(
        "INSERT INTO user (name) VALUES (?1)",
        ["Alice"],
    );


}
