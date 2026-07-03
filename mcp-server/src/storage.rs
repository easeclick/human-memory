/// SQLite-backed storage for entities, skills, and memory context.
use rusqlite::{params, Connection, Result as SqlResult};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entity {
    pub id: i64,
    pub name: String,
    pub entity_type: String,
    pub observations: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Relation {
    pub id: i64,
    pub from_entity: String,
    pub to_entity: String,
    pub relation_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skill {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub steps: Vec<String>,
    pub gotchas: Vec<String>,
    pub confidence: f64,
    pub tags: Vec<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Conflict {
    pub id: i64,
    pub entity_name: String,
    pub observation_a: String,
    pub observation_b: String,
    pub reason: String,
    pub detected_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Evolution {
    pub id: i64,
    pub suggestion: String,
    pub reason: String,
    pub mode: String,
    pub applied: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionContext {
    pub session_id: String,
    pub entities_reviewed: Vec<String>,
    pub skills_reviewed: Vec<String>,
    pub summary: String,
    pub saved_at: String,
}

pub struct Storage {
    conn: Connection,
}

impl Storage {
    pub fn open(db_path: &Path) -> SqlResult<Self> {
        let conn = Connection::open(db_path)?;
        let storage = Storage { conn };
        storage.init_tables()?;
        Ok(storage)
    }

    fn init_tables(&self) -> SqlResult<()> {
        self.conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS entities (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                name        TEXT NOT NULL UNIQUE,
                entity_type TEXT NOT NULL DEFAULT 'concept',
                created_at  TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at  TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS observations (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                entity_id   INTEGER NOT NULL,
                content     TEXT NOT NULL,
                created_at  TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (entity_id) REFERENCES entities(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS relations (
                id            INTEGER PRIMARY KEY AUTOINCREMENT,
                from_entity   TEXT NOT NULL,
                to_entity     TEXT NOT NULL,
                relation_type TEXT NOT NULL DEFAULT 'related_to',
                created_at    TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS skills (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                name        TEXT NOT NULL UNIQUE,
                description TEXT NOT NULL DEFAULT '',
                steps       TEXT NOT NULL DEFAULT '[]',
                gotchas     TEXT NOT NULL DEFAULT '[]',
                confidence  REAL NOT NULL DEFAULT 0.5,
                tags        TEXT NOT NULL DEFAULT '[]',
                created_at  TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at  TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS conflicts (
                id              INTEGER PRIMARY KEY AUTOINCREMENT,
                entity_name     TEXT NOT NULL,
                observation_a   TEXT NOT NULL,
                observation_b   TEXT NOT NULL,
                reason          TEXT NOT NULL DEFAULT '',
                resolved        INTEGER NOT NULL DEFAULT 0,
                detected_at     TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS session_contexts (
                id                  INTEGER PRIMARY KEY AUTOINCREMENT,
                session_id          TEXT NOT NULL UNIQUE,
                entities_reviewed   TEXT NOT NULL DEFAULT '[]',
                skills_reviewed     TEXT NOT NULL DEFAULT '[]',
                summary             TEXT NOT NULL DEFAULT '',
                saved_at            TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE INDEX IF NOT EXISTS idx_observations_entity ON observations(entity_id);
            CREATE INDEX IF NOT EXISTS idx_relations_from ON relations(from_entity);
            CREATE INDEX IF NOT EXISTS idx_relations_to ON relations(to_entity);
            CREATE TABLE IF NOT EXISTS evolutions (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                suggestion  TEXT NOT NULL,
                reason      TEXT NOT NULL DEFAULT '',
                mode        TEXT NOT NULL DEFAULT 'suggest',
                applied     INTEGER NOT NULL DEFAULT 0,
                created_at  TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE INDEX IF NOT EXISTS idx_conflicts_entity ON conflicts(entity_name);
            ",
        )?;
        Ok(())
    }

    // ── Entity CRUD with dedup ──

    /// Normalize name for dedup matching
    fn normalize_name(name: &str) -> String {
        name.to_lowercase()
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-' || *c == '_')
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Find entity by exact name or dedup-normalized name
    pub fn find_entity(&self, name: &str) -> SqlResult<Option<Entity>> {
        let normalized = Self::normalize_name(name);

        // Try exact match first
        let mut stmt = self.conn.prepare(
            "SELECT id, name, entity_type, created_at, updated_at FROM entities WHERE name = ?1",
        )?;
        let mut rows = stmt.query(params![name])?;
        if let Some(row) = rows.next()? {
            let entity = Entity {
                id: row.get(0)?,
                name: row.get(1)?,
                entity_type: row.get(2)?,
                observations: self.get_observations(row.get(0)?)?,
                created_at: row.get(3)?,
                updated_at: row.get(4)?,
            };
            return Ok(Some(entity));
        }

        // Try normalized match
        let mut stmt = self.conn.prepare("SELECT id, name, entity_type, created_at, updated_at FROM entities")?;
        let entities = stmt.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
            ))
        })?;

        for e in entities {
            let (id, name, entity_type, created_at, updated_at) = e?;
            if Self::normalize_name(&name) == normalized {
                return Ok(Some(Entity {
                    id,
                    name,
                    entity_type,
                    observations: self.get_observations(id)?,
                    created_at,
                    updated_at,
                }));
            }
        }
        Ok(None)
    }

    /// Search entities by name, type, and observation content
    pub fn search_entities(&self, query: &str) -> SqlResult<Vec<Entity>> {
        
        let pattern = format!("%{}%", query);
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT e.id, e.name, e.entity_type, e.created_at, e.updated_at FROM entities e LEFT JOIN observations o ON o.entity_id = e.id WHERE e.name LIKE ?1 OR e.entity_type LIKE ?1 OR o.content LIKE ?1 ORDER BY e.updated_at DESC LIMIT 50",
        )?;
        let entities = stmt.query_map(params![pattern], |row| {
            Ok(Entity {
                id: row.get(0)?,
                name: row.get(1)?,
                entity_type: row.get(2)?,
                observations: Vec::new(),
                created_at: row.get(3)?,
                updated_at: row.get(4)?,
            })
        })?;

        let mut result = Vec::new();
        for e in entities {
            let mut entity = e?;
            entity.observations = self.get_observations(entity.id)?;
            result.push(entity);
        }
        Ok(result)
    }

    /// Create entity only if not exists (dedup), returns (id, created: bool)
    pub fn create_entity(&self, name: &str, entity_type: &str, observations: Vec<String>) -> SqlResult<(i64, bool)> {
        // Check for duplicate
        if let Some(existing) = self.find_entity(name)? {
            // Add any new observations to existing entity
            for obs in &observations {
                if !existing.observations.contains(obs) {
                    self.add_observation(existing.id, obs)?;
                }
            }
            return Ok((existing.id, false));
        }

        
        self.conn.execute(
            "INSERT INTO entities (name, entity_type) VALUES (?1, ?2)",
            params![name, entity_type],
        )?;
        let id = self.conn.last_insert_rowid();

        for obs in &observations {
            self.conn.execute(
                "INSERT INTO observations (entity_id, content) VALUES (?1, ?2)",
                params![id, obs],
            )?;
        }

        Ok((id, true))
    }

    /// Get observations for entity
    fn get_observations(&self, entity_id: i64) -> SqlResult<Vec<String>> {
        
        let mut stmt = self.conn.prepare("SELECT content FROM observations WHERE entity_id = ?1 ORDER BY id")?;
        let obs: Vec<String> = stmt
            .query_map(params![entity_id], |row| row.get(0))?
            .filter_map(|r| r.ok())
            .collect();
        Ok(obs)
    }

    /// Add observation to entity
    pub fn add_observation(&self, entity_id: i64, content: &str) -> SqlResult<()> {
        
        self.conn.execute(
            "INSERT INTO observations (entity_id, content) VALUES (?1, ?2)",
            params![entity_id, content],
        )?;
        self.conn.execute(
            "UPDATE entities SET updated_at = datetime('now') WHERE id = ?1",
            params![entity_id],
        )?;
        Ok(())
    }

    /// Delete entity
    pub fn delete_entity(&self, name: &str) -> SqlResult<bool> {
        
        let deleted = self.conn.execute("DELETE FROM entities WHERE name = ?1", params![name])?;
        Ok(deleted > 0)
    }

    /// Update entity name and/or type
    pub fn update_entity(&self, current_name: &str, new_name: Option<&str>, new_type: Option<&str>) -> SqlResult<bool> {
        let entity = match self.find_entity(current_name)? {
            Some(e) => e,
            None => return Ok(false),
        };
        let final_name = new_name.unwrap_or(current_name);
        if let Some(name) = new_name {
            self.conn.execute(
                "UPDATE entities SET name = ?1, updated_at = datetime('now') WHERE id = ?2",
                params![name, entity.id],
            )?;
        }
        if let Some(etype) = new_type {
            self.conn.execute(
                "UPDATE entities SET entity_type = ?1, updated_at = datetime('now') WHERE id = ?2",
                params![etype, entity.id],
            )?;
        }
        // If renamed, update relation references
        if new_name.is_some() && final_name != current_name {
            self.conn.execute(
                "UPDATE relations SET from_entity = ?1 WHERE from_entity = ?2",
                params![final_name, current_name],
            )?;
            self.conn.execute(
                "UPDATE relations SET to_entity = ?1 WHERE to_entity = ?2",
                params![final_name, current_name],
            )?;
        }
        Ok(true)
    }

    /// Delete a specific observation by content
    pub fn delete_observation(&self, entity_name: &str, observation_content: &str) -> SqlResult<bool> {
        let entity = match self.find_entity(entity_name)? {
            Some(e) => e,
            None => return Ok(false),
        };
        let deleted = self.conn.execute(
            "DELETE FROM observations WHERE entity_id = ?1 AND content = ?2",
            params![entity.id, observation_content],
        )?;
        if deleted > 0 {
            self.conn.execute(
                "UPDATE entities SET updated_at = datetime('now') WHERE id = ?1",
                params![entity.id],
            )?;
        }
        Ok(deleted > 0)
    }

    pub fn list_entities(&self, entity_type: Option<&str>) -> SqlResult<Vec<Entity>> {
        

        let raw: Vec<(i64, String, String, String, String)> = if let Some(etype) = entity_type {
            let mut stmt = self.conn.prepare(
                "SELECT id, name, entity_type, created_at, updated_at FROM entities WHERE entity_type = ?1 ORDER BY updated_at DESC LIMIT 100"
            )?;
            let mut rows = stmt.query(params![etype])?;
            let mut acc = Vec::new();
            while let Some(row) = rows.next()? {
                acc.push((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?));
            }
            acc
        } else {
            let mut stmt = self.conn.prepare(
                "SELECT id, name, entity_type, created_at, updated_at FROM entities ORDER BY updated_at DESC LIMIT 100"
            )?;
            let mut rows = stmt.query([])?;
            let mut acc = Vec::new();
            while let Some(row) = rows.next()? {
                acc.push((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?));
            }
            acc
        };

        let mut result = Vec::new();
        for (id, name, etype, created_at, updated_at) in raw {
            let observations = self.get_observations(id)?;
            result.push(Entity { id, name, entity_type: etype, observations, created_at, updated_at });
        }
        Ok(result)
    }

    // ── Relations ──

    pub fn create_relation(&self, from_entity: &str, to_entity: &str, relation_type: &str) -> SqlResult<()> {
        
        self.conn.execute(
            "INSERT INTO relations (from_entity, to_entity, relation_type) VALUES (?1, ?2, ?3)",
            params![from_entity, to_entity, relation_type],
        )?;
        Ok(())
    }

    pub fn get_relations(&self, entity_name: &str) -> SqlResult<Vec<Relation>> {
        
        let mut stmt = self.conn.prepare(
            "SELECT id, from_entity, to_entity, relation_type FROM relations WHERE from_entity = ?1 OR to_entity = ?1",
        )?;
        let relations = stmt
            .query_map(params![entity_name], |row| {
                Ok(Relation {
                    id: row.get(0)?,
                    from_entity: row.get(1)?,
                    to_entity: row.get(2)?,
                    relation_type: row.get(3)?,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();
        Ok(relations)
    }

    pub fn read_graph(&self) -> SqlResult<Vec<Relation>> {
        
        let mut stmt = self.conn.prepare("SELECT id, from_entity, to_entity, relation_type FROM relations ORDER BY id")?;
        let relations = stmt
            .query_map([], |row| {
                Ok(Relation {
                    id: row.get(0)?,
                    from_entity: row.get(1)?,
                    to_entity: row.get(2)?,
                    relation_type: row.get(3)?,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();
        Ok(relations)
    }

    // ── Skills (procedural memory, replaces core-memory-mcp) ──

    pub fn create_skill(&self, name: &str, description: &str, steps: Vec<String>, gotchas: Vec<String>, confidence: f64, tags: Vec<String>) -> SqlResult<(i64, bool)> {
        

        // Check if skill already exists
        let mut stmt = self.conn.prepare("SELECT id FROM skills WHERE name = ?1")?;
        let existing: Option<i64> = stmt.query_map(params![name], |row| row.get(0))?
            .filter_map(|r| r.ok())
            .next();

        if let Some(id) = existing {
            // Update existing
            let steps_json = serde_json::to_string(&steps).unwrap_or_default();
            let gotchas_json = serde_json::to_string(&gotchas).unwrap_or_default();
            let tags_json = serde_json::to_string(&tags).unwrap_or_default();
            self.conn.execute(
                "UPDATE skills SET description = ?1, steps = ?2, gotchas = ?3, confidence = ?4, tags = ?5, updated_at = datetime('now') WHERE id = ?6",
                params![description, steps_json, gotchas_json, confidence, tags_json, id],
            )?;
            Ok((id, false))
        } else {
            let steps_json = serde_json::to_string(&steps).unwrap_or_default();
            let gotchas_json = serde_json::to_string(&gotchas).unwrap_or_default();
            let tags_json = serde_json::to_string(&tags).unwrap_or_default();
            self.conn.execute(
                "INSERT INTO skills (name, description, steps, gotchas, confidence, tags) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![name, description, steps_json, gotchas_json, confidence, tags_json],
            )?;
            let id = self.conn.last_insert_rowid();
            Ok((id, true))
        }
    }

    pub fn list_skills(&self, keyword: Option<&str>) -> SqlResult<Vec<Skill>> {
        
        let (sql, params_vec): (String, Vec<Box<dyn rusqlite::types::ToSql>>) = if let Some(kw) = keyword {
            let pattern = format!("%{}%", kw);
            ("SELECT id, name, description, steps, gotchas, confidence, tags, created_at FROM skills WHERE name LIKE ?1 OR description LIKE ?1 OR tags LIKE ?1 ORDER BY confidence DESC".to_string(),
             vec![Box::new(pattern) as Box<dyn rusqlite::types::ToSql>])
        } else {
            ("SELECT id, name, description, steps, gotchas, confidence, tags, created_at FROM skills ORDER BY confidence DESC".to_string(), vec![])
        };

        let mut stmt = self.conn.prepare(&sql)?;
        let param_refs: Vec<&dyn rusqlite::types::ToSql> = params_vec.iter().map(|p| p.as_ref()).collect();
        let skills = stmt.query_map(param_refs.as_slice(), |row| {
            Ok(Skill {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                steps: serde_json::from_str(&row.get::<_, String>(3)?).unwrap_or_default(),
                gotchas: serde_json::from_str(&row.get::<_, String>(4)?).unwrap_or_default(),
                confidence: row.get(5)?,
                tags: serde_json::from_str(&row.get::<_, String>(6)?).unwrap_or_default(),
                created_at: row.get(7)?,
            })
        })?;
        let result: Vec<Skill> = skills.filter_map(|r| r.ok()).collect();
        Ok(result)
    }

    // ── Conflict Detection ──

    /// Detect contradictory observations within an entity
    /// Simple heuristic: observations containing "don't"/"no"/"not" vs positive statements about the same thing
    pub fn detect_conflicts(&self) -> SqlResult<Vec<Conflict>> {
        

        // Get all entities with multiple observations
        let mut stmt = self.conn.prepare(
            "SELECT e.name, o.content FROM observations o JOIN entities e ON o.entity_id = e.id ORDER BY e.id"
        )?;
        let obs: Vec<(String, String)> = stmt
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .filter_map(|r| r.ok())
            .collect();

        let mut conflicts = Vec::new();
        // Group by entity
        use std::collections::HashMap;
        let mut grouped: HashMap<String, Vec<String>> = HashMap::new();
        for (entity, obs_content) in &obs {
            grouped.entry(entity.clone()).or_default().push(obs_content.clone());
        }

        for (entity_name, observations) in &grouped {
            if observations.len() < 2 {
                continue;
            }

            // Simple conflict: one says X, another says not X
            for i in 0..observations.len() {
                for j in i + 1..observations.len() {
                    let a = &observations[i];
                    let b = &observations[j];
                    let a_lower = a.to_lowercase();
                    let b_lower = b.to_lowercase();

                    // Detect negations
                    let a_negated = a_lower.contains("don't") || a_lower.contains("not ")
                        || a_lower.contains("never") || a_lower.starts_with("no ");
                    let b_negated = b_lower.contains("don't") || b_lower.contains("not ")
                        || b_lower.contains("never") || b_lower.starts_with("no ");

                    if a_negated != b_negated {
                        // Check if they're about the same thing (significant word overlap)
                        let a_words: std::collections::HashSet<_> = a_lower.split_whitespace().collect();
                        let b_words: std::collections::HashSet<_> = b_lower.split_whitespace().collect();
                        let common: Vec<&&str> = a_words.intersection(&b_words).collect();

                        if common.len() >= 2 {
                            // Remove stop words for better matching
                            let stop_words = ["the", "a", "an", "is", "was", "are", "were", "it", "to", "in", "of", "for"];
                            let meaningful: Vec<&str> = common.iter().filter(|w| !stop_words.contains(**w)).map(|w| *w).copied().collect();

                            if !meaningful.is_empty() {
                                let reason = format!(
                                    "Contradiction about '{}': one says positive, another negative",
                                    meaningful.join(", ")
                                );
                                conflicts.push(Conflict {
                                    id: 0,
                                    entity_name: entity_name.clone(),
                                    observation_a: a.clone(),
                                    observation_b: b.clone(),
                                    reason,
                                    detected_at: String::new(),
                                });
                            }
                        }
                    }
                }
            }
        }

        // Store conflicts in DB
        for conflict in &conflicts {
            self.conn.execute(
                "INSERT INTO conflicts (entity_name, observation_a, observation_b, reason) VALUES (?1, ?2, ?3, ?4)",
                params![conflict.entity_name, conflict.observation_a, conflict.observation_b, conflict.reason],
            )?;
        }

        // Return all unresolved conflicts
        let mut stmt = self.conn.prepare(
            "SELECT id, entity_name, observation_a, observation_b, reason, detected_at FROM conflicts WHERE resolved = 0 ORDER BY detected_at DESC",
        )?;
        let saved_conflicts = stmt
            .query_map([], |row| {
                Ok(Conflict {
                    id: row.get(0)?,
                    entity_name: row.get(1)?,
                    observation_a: row.get(2)?,
                    observation_b: row.get(3)?,
                    reason: row.get(4)?,
                    detected_at: row.get(5)?,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();
        Ok(saved_conflicts)
    }

    /// Merge entity A into entity B (move all observations and relations)
    pub fn merge_entities(&self, from_name: &str, into_name: &str) -> SqlResult<String> {
        let from = match self.find_entity(from_name)? {
            Some(e) => e,
            None => return Ok(format!("Entity '{}' not found", from_name)),
        };
        let into = match self.find_entity(into_name)? {
            Some(e) => e,
            None => return Ok(format!("Target entity '{}' not found", into_name)),
        };

        // Move observations from 'from' to 'into'
        let mut merged_count = 0;
        for obs in &from.observations {
            if !into.observations.contains(obs) {
                self.add_observation(into.id, obs)?;
                merged_count += 1;
            }
        }

        // Move relations
        let rels = self.get_relations(from_name)?;
        for rel in &rels {
            if rel.from_entity == from_name {
                self.create_relation(into_name, &rel.to_entity, &rel.relation_type)?;
            } else {
                self.create_relation(&rel.from_entity, into_name, &rel.relation_type)?;
            }
        }

        // Delete the old entity
        self.delete_entity(from_name)?;

        Ok(format!(
            "Merged '{}' into '{}'. {} observations moved, {} relations updated.",
            from_name, into_name, merged_count, rels.len()
        ))
    }

    // ── Session Context ──

    pub fn save_session_context(&self, session_id: &str, entities_reviewed: Vec<String>, skills_reviewed: Vec<String>, summary: &str) -> SqlResult<()> {
        
        let entities_json = serde_json::to_string(&entities_reviewed).unwrap_or_default();
        let skills_json = serde_json::to_string(&skills_reviewed).unwrap_or_default();
        self.conn.execute(
            "INSERT OR REPLACE INTO session_contexts (session_id, entities_reviewed, skills_reviewed, summary) VALUES (?1, ?2, ?3, ?4)",
            params![session_id, entities_json, skills_json, summary],
        )?;
        Ok(())
    }

    pub fn get_latest_session_context(&self) -> SqlResult<Option<SessionContext>> {
        
        let mut stmt = self.conn.prepare(
            "SELECT session_id, entities_reviewed, skills_reviewed, summary, saved_at FROM session_contexts ORDER BY id DESC LIMIT 1",
        )?;
        let result = stmt.query_map([], |row| {
            Ok(SessionContext {
                session_id: row.get(0)?,
                entities_reviewed: serde_json::from_str(&row.get::<_, String>(1)?).unwrap_or_default(),
                skills_reviewed: serde_json::from_str(&row.get::<_, String>(2)?).unwrap_or_default(),
                summary: row.get(3)?,
                saved_at: row.get(4)?,
            })
        })?;
        for r in result {
            return Ok(Some(r?));
        }
        Ok(None)
    }

    // ── Stats ──

    pub fn get_stats(&self) -> SqlResult<serde_json::Value> {
        
        let entity_count: i64 = self.conn.query_row("SELECT COUNT(*) FROM entities", [], |row| row.get(0))?;
        let obs_count: i64 = self.conn.query_row("SELECT COUNT(*) FROM observations", [], |row| row.get(0))?;
        let skill_count: i64 = self.conn.query_row("SELECT COUNT(*) FROM skills", [], |row| row.get(0))?;
        let relation_count: i64 = self.conn.query_row("SELECT COUNT(*) FROM relations", [], |row| row.get(0))?;
        let conflict_count: i64 = self.conn.query_row("SELECT COUNT(*) FROM conflicts WHERE resolved = 0", [], |row| row.get(0))?;
        let session_count: i64 = self.conn.query_row("SELECT COUNT(*) FROM session_contexts", [], |row| row.get(0))?;

        Ok(serde_json::json!({
            "entities": entity_count,
            "observations": obs_count,
            "skills": skill_count,
            "relations": relation_count,
            "unresolved_conflicts": conflict_count,
            "sessions": session_count
        }))
    }

    pub fn is_healthy(&self) -> bool {
        self.conn.query_row("SELECT 1", [], |r| r.get::<_, i64>(0)).is_ok()
    }

    // ── Evolution Tracking ──

    pub fn log_evolution(&self, suggestion: &str, reason: &str, mode: &str, applied: bool) -> SqlResult<i64> {
        self.conn.execute(
            "INSERT INTO evolutions (suggestion, reason, mode, applied) VALUES (?1, ?2, ?3, ?4)",
            params![suggestion, reason, mode, applied as i64],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn get_evolution_history(&self) -> SqlResult<Vec<Evolution>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, suggestion, reason, mode, applied, created_at FROM evolutions ORDER BY id DESC LIMIT 50",
        )?;
        let evolutions = stmt
            .query_map([], |row| {
                Ok(Evolution {
                    id: row.get(0)?,
                    suggestion: row.get(1)?,
                    reason: row.get(2)?,
                    mode: row.get(3)?,
                    applied: row.get(4)?,
                    created_at: row.get(5)?,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();
        Ok(evolutions)
    }
}

/// Dual-storage container: user profile (cross-project) + project-specific.
pub struct StorageSet {
    pub user: Storage,
    pub project: Storage,
}

impl StorageSet {
    pub fn open(user_path: &Path, project_path: &Path) -> SqlResult<Self> {
        let user = Storage::open(user_path)?;
        let project = Storage::open(project_path)?;
        Ok(StorageSet { user, project })
    }

    pub fn get_aggregate_stats(&self) -> SqlResult<serde_json::Value> {
        let user_stats = self.user.get_stats()?;
        let project_stats = self.project.get_stats()?;

        let add = |key: &str| -> i64 {
            user_stats.get(key).and_then(|v| v.as_i64()).unwrap_or(0)
                + project_stats.get(key).and_then(|v| v.as_i64()).unwrap_or(0)
        };

        Ok(serde_json::json!({
            "user": user_stats,
            "project": project_stats,
            "total": {
                "entities": add("entities"),
                "observations": add("observations"),
                "skills": project_stats.get("skills"),
                "relations": project_stats.get("relations"),
                "unresolved_conflicts": project_stats.get("unresolved_conflicts"),
                "sessions": project_stats.get("sessions"),
            }
        }))
    }

    pub fn diagnose(&self) -> SqlResult<serde_json::Value> {
        let user_ok = self.user.is_healthy();
        let project_ok = self.project.is_healthy();
        let stats = self.get_aggregate_stats()?;
        Ok(serde_json::json!({
            "status": if user_ok && project_ok { "healthy" } else { "degraded" },
            "user_db": { "reachable": user_ok },
            "project_db": { "reachable": project_ok },
            "stats": stats
        }))
    }
}
