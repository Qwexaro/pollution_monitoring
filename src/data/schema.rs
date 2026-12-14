use crate::domain::security::compute_sha256;
use chrono::Local;
use rusqlite::{params, Connection, Result};

pub fn initialize_database(conn: &Connection) -> Result<()> {
    conn.execute("PRAGMA foreign_keys = ON;", [])?;
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS Sources (
            ID_Source INTEGER PRIMARY KEY AUTOINCREMENT,
            Name TEXT NOT NULL,
            Address TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS Emissions (
            ID_Emission INTEGER PRIMARY KEY AUTOINCREMENT,
            ID_Source INTEGER NOT NULL,
            Count REAL NOT NULL,
            Text TEXT NOT NULL,
            Date TEXT NOT NULL,
            FOREIGN KEY (ID_Source) REFERENCES Sources(ID_Source) ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS Users (
            ID_User INTEGER PRIMARY KEY AUTOINCREMENT,
            Username TEXT NOT NULL UNIQUE,
            PasswordHash TEXT NOT NULL,
            Role TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS AuditLogs (
            ID_Log INTEGER PRIMARY KEY AUTOINCREMENT,
            Timestamp TEXT NOT NULL,
            Username TEXT NOT NULL,
            Action TEXT NOT NULL,
            EntityName TEXT NOT NULL,
            Details TEXT NOT NULL
        );
        ",
    )?;

    let user_count: i32 = conn.query_row("SELECT COUNT(*) FROM Users", [], |r| r.get(0))?;
    if user_count == 0 {
        conn.execute(
            "INSERT INTO Users (Username, PasswordHash, Role) VALUES (?1, ?2, ?3)",
            params!["admin", compute_sha256("admin"), "Admin"],
        )?;
        conn.execute(
            "INSERT INTO Users (Username, PasswordHash, Role) VALUES (?1, ?2, ?3)",
            params!["user", compute_sha256("user"), "User"],
        )?;
    }

    let source_count: i32 = conn.query_row("SELECT COUNT(*) FROM Sources", [], |r| r.get(0))?;
    if source_count == 0 {
        conn.execute(
            "INSERT INTO Sources (Name, Address) VALUES (?1, ?2)",
            params!["ТЭЦ-1", "ул. Промышленная, 14"],
        )?;
        let s1 = conn.last_insert_rowid();

        conn.execute(
            "INSERT INTO Sources (Name, Address) VALUES (?1, ?2)",
            params!["Химкомбинат «Азот»", "Заводское шоссе, 5"],
        )?;
        let s2 = conn.last_insert_rowid();

        let date = Local::now().format("%d.%m.%Y").to_string();
        conn.execute(
            "INSERT INTO Emissions (ID_Source, Count, Text, Date) VALUES (?1, ?2, ?3, ?4)",
            params![s1, 125.5, "Диоксид серы", &date],
        )?;
        conn.execute(
            "INSERT INTO Emissions (ID_Source, Count, Text, Date) VALUES (?1, ?2, ?3, ?4)",
            params![s1, 42.0, "Оксид углерода", &date],
        )?;
        conn.execute(
            "INSERT INTO Emissions (ID_Source, Count, Text, Date) VALUES (?1, ?2, ?3, ?4)",
            params![s2, 310.8, "Аммиак", &date],
        )?;
    }
    Ok(())
}
