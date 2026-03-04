use rusqlite::{Connection, Result, params};

fn main() -> Result<()> {
    // buka atau buat database todo.db
    let conn = Connection::open("todo.db")?;

    // buat table kalau belum ada
    conn.execute(
        "CREATE TABLE IF NOT EXISTS todo (
            id    INTEGER PRIMARY KEY,
            task  TEXT NOT NULL,
            done  INTEGER NOT NULL
        )",
        [],
    )?;

    // insert data
    conn.execute(
        "INSERT INTO todo (task, done) VALUES (?1, ?2)",
        params!["Belajar Rust", 0],
    )?;

    // query semua data
    let mut stmt = conn.prepare("SELECT id, task, done FROM todo")?;
    let todo_iter = stmt.query_map([], |row| {
        Ok((
            row.get::<_, i32>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, i32>(2)?,
        ))
    })?;

    for todo in todo_iter {
        let (id, task, done) = todo?;
        println!("{} [{}] {}", id, if done == 1 { "✔" } else { " " }, task);
    }

    Ok(())
}
