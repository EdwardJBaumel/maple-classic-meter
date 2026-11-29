use std::path::Path;

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::session::CompletedRun;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapSummary {
    pub map_name: String,
    pub runs: u32,
    pub total_active_secs: u64,
    pub avg_exp_per_hr: f64,
    pub avg_net_mesos_per_hr: f64,
}

/// Local-first SQLite session history store (zero cloud backend, zero telemetry).
pub struct SessionStore {
    conn: Connection,
}

impl SessionStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        let conn = Connection::open(path)?;
        let store = Self { conn };
        store.init_schema()?;
        Ok(store)
    }

    pub fn open_in_memory() -> Result<Self, StorageError> {
        let conn = Connection::open_in_memory()?;
        let store = Self { conn };
        store.init_schema()?;
        Ok(store)
    }

    fn init_schema(&self) -> Result<(), StorageError> {
        self.conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            CREATE TABLE IF NOT EXISTS runs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                started_at_ms INTEGER NOT NULL,
                ended_at_ms INTEGER NOT NULL,
                active_secs INTEGER NOT NULL,
                map_name TEXT NOT NULL,
                level_start INTEGER NOT NULL,
                level_end INTEGER NOT NULL,
                class_name TEXT NOT NULL,
                party_size INTEGER NOT NULL,
                exp_gained INTEGER NOT NULL,
                exp_per_hr REAL NOT NULL,
                gross_mesos INTEGER NOT NULL,
                potion_cost INTEGER NOT NULL,
                ammo_cost INTEGER NOT NULL,
                etc_value INTEGER NOT NULL,
                net_mesos_per_hr REAL NOT NULL,
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE INDEX IF NOT EXISTS idx_runs_map ON runs(map_name);
            CREATE INDEX IF NOT EXISTS idx_runs_started ON runs(started_at_ms DESC);
            CREATE TABLE IF NOT EXISTS character_profiles (
                name TEXT PRIMARY KEY,
                class_name TEXT NOT NULL,
                level INTEGER NOT NULL,
                profile_json TEXT NOT NULL,
                updated_at_ms INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS app_settings (
                key TEXT PRIMARY KEY,
                value_json TEXT NOT NULL
            );
            ",
        )?;
        Ok(())
    }

    pub fn insert_run(&self, run: &CompletedRun) -> Result<i64, StorageError> {
        self.conn.execute(
            "INSERT INTO runs (
                started_at_ms, ended_at_ms, active_secs, map_name,
                level_start, level_end, class_name, party_size,
                exp_gained, exp_per_hr, gross_mesos, potion_cost,
                ammo_cost, etc_value, net_mesos_per_hr, notes
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
            params![
                run.started_at_ms as i64,
                run.ended_at_ms as i64,
                run.active_secs as i64,
                run.map_name,
                run.level_start as i64,
                run.level_end as i64,
                run.class_name,
                run.party_size as i64,
                run.exp_gained as i64,
                run.exp_per_hr,
                run.gross_mesos as i64,
                run.potion_cost as i64,
                run.ammo_cost as i64,
                run.etc_value as i64,
                run.net_mesos_per_hr,
                run.notes,
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn list_runs(&self, limit: usize) -> Result<Vec<CompletedRun>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, started_at_ms, ended_at_ms, active_secs, map_name,
                    level_start, level_end, class_name, party_size,
                    exp_gained, exp_per_hr, gross_mesos, potion_cost,
                    ammo_cost, etc_value, net_mesos_per_hr, notes
             FROM runs ORDER BY started_at_ms DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |r| {
            Ok(CompletedRun {
                id: Some(r.get(0)?),
                started_at_ms: r.get::<_, i64>(1)? as u64,
                ended_at_ms: r.get::<_, i64>(2)? as u64,
                active_secs: r.get::<_, i64>(3)? as u64,
                map_name: r.get(4)?,
                level_start: r.get::<_, i64>(5)? as u8,
                level_end: r.get::<_, i64>(6)? as u8,
                class_name: r.get(7)?,
                party_size: r.get::<_, i64>(8)? as u8,
                exp_gained: r.get::<_, i64>(9)? as u64,
                exp_per_hr: r.get(10)?,
                gross_mesos: r.get::<_, i64>(11)? as u64,
                potion_cost: r.get::<_, i64>(12)? as u64,
                ammo_cost: r.get::<_, i64>(13)? as u64,
                etc_value: r.get::<_, i64>(14)? as u64,
                net_mesos_per_hr: r.get(15)?,
                notes: r.get(16)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn map_summaries(&self) -> Result<Vec<MapSummary>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT map_name,
                    COUNT(*) as runs,
                    SUM(active_secs) as total_secs,
                    AVG(exp_per_hr) as avg_exp_hr,
                    AVG(net_mesos_per_hr) as avg_net_hr
             FROM runs
             GROUP BY map_name
             ORDER BY avg_exp_hr DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(MapSummary {
                map_name: r.get(0)?,
                runs: r.get::<_, i64>(1)? as u32,
                total_active_secs: r.get::<_, i64>(2)? as u64,
                avg_exp_per_hr: r.get(3)?,
                avg_net_mesos_per_hr: r.get(4)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn rename_map(&self, run_id: i64, new_map_name: &str) -> Result<(), StorageError> {
        self.conn.execute(
            "UPDATE runs SET map_name = ?1 WHERE id = ?2",
            params![new_map_name, run_id],
        )?;
        Ok(())
    }

    pub fn export_csv(&self) -> Result<String, StorageError> {
        let runs = self.list_runs(10_000)?;
        let mut csv = String::from(
            "id,map_name,class_name,party_size,level_start,level_end,active_secs,exp_gained,exp_per_hr,gross_mesos,potion_cost,ammo_cost,etc_value,net_mesos_per_hr\n",
        );
        for r in runs {
            csv.push_str(&format!(
                "{},\"{}\",\"{}\",{},{},{},{},{},{:.1},{},{},{},{},{:.1}\n",
                r.id.unwrap_or(0),
                r.map_name.replace('"', "\"\""),
                r.class_name.replace('"', "\"\""),
                r.party_size,
                r.level_start,
                r.level_end,
                r.active_secs,
                r.exp_gained,
                r.exp_per_hr,
                r.gross_mesos,
                r.potion_cost,
                r.ammo_cost,
                r.etc_value,
                r.net_mesos_per_hr,
            ));
        }
        Ok(csv)
    }

    pub fn save_character_profile(
        &self,
        profile: &crate::character::CharacterProfile,
        updated_at_ms: u64,
    ) -> Result<(), StorageError> {
        let json = serde_json::to_string(profile)?;
        self.conn.execute(
            "INSERT INTO character_profiles (name, class_name, level, profile_json, updated_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(name) DO UPDATE SET
               class_name = excluded.class_name,
               level = excluded.level,
               profile_json = excluded.profile_json,
               updated_at_ms = excluded.updated_at_ms",
            params![
                profile.name,
                profile.class_name,
                profile.level as i64,
                json,
                updated_at_ms as i64
            ],
        )?;
        Ok(())
    }

    pub fn list_character_profiles(
        &self,
    ) -> Result<Vec<crate::character::CharacterProfile>, StorageError> {
        let mut stmt = self
            .conn
            .prepare("SELECT profile_json FROM character_profiles ORDER BY updated_at_ms DESC")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            let raw = row?;
            out.push(serde_json::from_str(&raw)?);
        }
        Ok(out)
    }

    pub fn save_setting<T: Serialize>(&self, key: &str, value: &T) -> Result<(), StorageError> {
        let json = serde_json::to_string(value)?;
        self.conn.execute(
            "INSERT INTO app_settings (key, value_json) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json",
            params![key, json],
        )?;
        Ok(())
    }

    pub fn load_setting<T: for<'de> Deserialize<'de>>(
        &self,
        key: &str,
    ) -> Result<Option<T>, StorageError> {
        let mut stmt = self
            .conn
            .prepare("SELECT value_json FROM app_settings WHERE key = ?1")?;
        let mut rows = stmt.query(params![key])?;
        if let Some(row) = rows.next()? {
            let raw: String = row.get(0)?;
            Ok(Some(serde_json::from_str(&raw)?))
        } else {
            Ok(None)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persists_queries_summarizes_and_exports_runs() {
        let store = SessionStore::open_in_memory().unwrap();
        let run = CompletedRun {
            id: None,
            started_at_ms: 1_000,
            ended_at_ms: 901_000,
            active_secs: 900,
            map_name: "Forgotten Hollow".to_string(),
            level_start: 49,
            level_end: 49,
            class_name: "Night Walker".to_string(),
            party_size: 1,
            exp_gained: 62_500,
            exp_per_hr: 250_000.0,
            gross_mesos: 45_000,
            potion_cost: 6_000,
            ammo_cost: 18_000,
            etc_value: 4_200,
            net_mesos_per_hr: 100_800.0,
            notes: "Solo Kumbi".to_string(),
        };
        let id = store.insert_run(&run).unwrap();
        assert!(id > 0);
        let list = store.list_runs(10).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].map_name, "Forgotten Hollow");

        let summaries = store.map_summaries().unwrap();
        assert_eq!(summaries.len(), 1);
        assert_eq!(summaries[0].runs, 1);

        let csv = store.export_csv().unwrap();
        assert!(csv.contains("Forgotten Hollow"));

        store.save_setting("test_k", &42u32).unwrap();
        assert_eq!(store.load_setting::<u32>("test_k").unwrap(), Some(42));
        store.save_setting("test_k", &99u32).unwrap();
        assert_eq!(store.load_setting::<u32>("test_k").unwrap(), Some(99));
    }
}
