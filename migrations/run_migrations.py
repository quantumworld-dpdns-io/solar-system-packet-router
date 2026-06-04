#!/usr/bin/env python3
"""Database migration runner for Solar System Packet Router."""
import os
import sys
import glob
import sqlite3


def run_migrations(db_path: str, migrations_dir: str) -> None:
    conn = sqlite3.connect(db_path)
    cursor = conn.cursor()

    cursor.execute("""
        CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            filename TEXT NOT NULL,
            applied_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
        )
    """)
    conn.commit()

    applied = set()
    cursor.execute("SELECT version FROM schema_migrations")
    for row in cursor.fetchall():
        applied.add(row[0])

    sql_files = sorted(glob.glob(os.path.join(migrations_dir, "*.sql")))

    for filepath in sql_files:
        filename = os.path.basename(filepath)
        version = int(filename.split("_")[0])

        if version in applied:
            print(f"  [skip] {filename} (already applied)")
            continue

        print(f"  [apply] {filename}")
        with open(filepath) as f:
            sql = f.read()
        cursor.executescript(sql)

        cursor.execute(
            "INSERT INTO schema_migrations (version, filename) VALUES (?, ?)",
            (version, filename),
        )
        conn.commit()

    conn.close()
    print(f"\nMigrations complete. {len(sql_files)} files processed.")


if __name__ == "__main__":
    db_path = sys.argv[1] if len(sys.argv) > 1 else "dtn.db"
    migrations_dir = sys.argv[2] if len(sys.argv) > 2 else os.path.dirname(__file__)
    print(f"Running migrations on {db_path}...")
    run_migrations(db_path, migrations_dir)
