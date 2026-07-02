/// MCP JSON-RPC 2.0 protocol types and message handler.
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Deserialize)]
pub struct MCPRequest {
    pub jsonrpc: String,
    pub id: Option<Value>,
    pub method: String,
    pub params: Option<Value>,
}

#[derive(Debug, Serialize)]
pub struct MCPResponse {
    pub jsonrpc: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<MCPError>,
}

#[derive(Debug, Serialize)]
pub struct MCPError {
    pub code: i64,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl MCPResponse {
    pub fn success(id: Option<Value>, result: Value) -> Self {
        MCPResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(result),
            error: None,
        }
    }

    pub fn error(id: Option<Value>, code: i64, message: &str) -> Self {
        MCPResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: None,
            error: Some(MCPError {
                code,
                message: message.to_string(),
                data: None,
            }),
        }
    }
}

/// Tool definition returned from tools/list
#[derive(Debug, Serialize)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
}

/// Tool implementations
pub mod tools {
    use super::*;
    use crate::storage::Storage;
    use std::sync::Mutex;

    pub fn handle_call(
        storage: &Mutex<Storage>,
        tool_name: &str,
        args: &Value,
    ) -> Result<Value, String> {
        match tool_name {
            "load_memory_context" => load_memory_context(storage),
            "save_fact" => save_fact(storage, args),
            "edit_fact" => edit_fact(storage, args),
            "delete_fact" => delete_fact(storage, args),
            "save_skill" => save_skill(storage, args),
            "retain" => retain(storage, args),
            "recall" => recall(storage, args),
            "search" => search(storage, args),
            "list_entities" => list_entities(storage, args),
            "list_skills" => list_skills(storage, args),
            "create_relation" => create_relation(storage, args),
            "read_graph" => read_graph(storage),
            "detect_conflicts" => detect_conflicts(storage),
            "merge_entities" => merge_entities(storage, args),
            "consolidate" => consolidate(storage, args),
            "stats" => stats(storage),
            _ => Err(format!("Unknown tool: {}", tool_name)),
        }
    }

    pub fn get_definitions() -> Vec<ToolDefinition> {
        vec![
            ToolDefinition {
                name: "load_memory_context".into(),
                description: "[REPLACES 3-step protocol] One-step session start. Loads memory context from knowledge graph (entities), skills, last session, and returns a unified summary. Call this ONCE at session start instead of search_nodes + search_graph + mem-find separately.".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {},
                    "description": "No arguments needed. Returns complete memory context."
                }),
            },
            ToolDefinition {
                name: "save_fact".into(),
                description: "Save a fact to the knowledge graph. Automatically deduplicates by normalized name — if an entity with the same name exists, new observations are appended instead of creating a duplicate.".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "name": { "type": "string", "description": "Entity name (unique identifier)" },
                        "entityType": { "type": "string", "description": "Type: service | concept | convention | decision | preference | person | organization | tool | bug", "default": "concept" },
                        "observations": { "type": "array", "items": { "type": "string" }, "description": "Atomic facts about this entity" }
                    },
                    "required": ["name", "observations"]
                }),
            },
            ToolDefinition {
                name: "edit_fact".into(),
                description: "Edit an existing entity: rename it, change its type, or add/remove observations. Use forget_observations to remove specific ones.".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "name": { "type": "string", "description": "Current entity name" },
                        "newName": { "type": "string", "description": "Optional new name (rename)" },
                        "entityType": { "type": "string", "description": "Optional new entity type" },
                        "addObservations": { "type": "array", "items": { "type": "string" }, "description": "Optional observations to add" },
                        "forgetObservations": { "type": "array", "items": { "type": "string" }, "description": "Optional observations to remove" }
                    },
                    "required": ["name"]
                }),
            },
            ToolDefinition {
                name: "delete_fact".into(),
                description: "Permanently delete an entity and all its observations from the knowledge graph.".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "name": { "type": "string", "description": "Entity name to delete" }
                    },
                    "required": ["name"]
                }),
            },
            ToolDefinition {
                name: "retain".into(),
                description: "[Auto memory extraction] Batch-save multiple facts at once. Call this periodically during a session to persist knowledge. The agent should extract structured facts from conversation and call retain().".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "facts": {
                            "type": "array",
                            "items": {
                                "type": "object",
                                "properties": {
                                    "name": { "type": "string", "description": "Entity name" },
                                    "entityType": { "type": "string", "description": "Type: service | concept | convention | decision | preference | person | organization | tool | bug", "default": "concept" },
                                    "observations": { "type": "array", "items": { "type": "string" }, "description": "Atomic facts" }
                                },
                                "required": ["name", "observations"]
                            },
                            "description": "Array of facts to persist"
                        }
                    },
                    "required": ["facts"]
                }),
            },
            ToolDefinition {
                name: "recall".into(),
                description: "[Enhanced search] Search entities and skills with scoring/ranking. Returns relevant facts ordered by match strength.".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "query": { "type": "string", "description": "Search query" },
                        "limit": { "type": "number", "description": "Max results (default 10)", "default": 10 }
                    },
                    "required": ["query"]
                }),
            },
            ToolDefinition {
                name: "save_skill".into(),
                description: "[REPLACES core-memory-mcp] Save a reusable skill/procedure. Stored in the same database as knowledge graph — no separate MCP server needed. Supports versioning via confidence updates.".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "name": { "type": "string", "description": "Unique skill name" },
                        "description": { "type": "string", "description": "What problem this skill solves" },
                        "steps": { "type": "array", "items": { "type": "string" }, "description": "Step-by-step approach" },
                        "gotchas": { "type": "array", "items": { "type": "string" }, "description": "Known pitfalls / things to watch out for" },
                        "confidence": { "type": "number", "description": "Confidence score 0.0-1.0", "default": 0.5 },
                        "tags": { "type": "array", "items": { "type": "string" }, "description": "Search tags" }
                    },
                    "required": ["name"]
                }),
            },
            ToolDefinition {
                name: "search".into(),
                description: "Unified search across both entities and skills. Replaces separate search_nodes + list_skills calls.".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "query": { "type": "string", "description": "Search query" }
                    },
                    "required": ["query"]
                }),
            },
            ToolDefinition {
                name: "list_entities".into(),
                description: "List all entities, optionally filtered by type.".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "entityType": { "type": "string", "description": "Optional type filter" }
                    }
                }),
            },
            ToolDefinition {
                name: "list_skills".into(),
                description: "Browse saved skills, optionally filtered by keyword.".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "keyword": { "type": "string", "description": "Optional keyword filter" }
                    }
                }),
            },
            ToolDefinition {
                name: "create_relation".into(),
                description: "Create a relation between two entities.".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "from": { "type": "string", "description": "Source entity name" },
                        "to": { "type": "string", "description": "Target entity name" },
                        "relationType": { "type": "string", "description": "Type: depends_on | implements | uses | extends | contradicts | related_to | part_of", "default": "related_to" }
                    },
                    "required": ["from", "to"]
                }),
            },
            ToolDefinition {
                name: "read_graph".into(),
                description: "Read the complete relation graph.".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {}
                }),
            },
            ToolDefinition {
                name: "detect_conflicts".into(),
                description: "Scan for contradictory observations in the knowledge graph (e.g., 'use port 3000' vs 'don't use port 3000'). Returns list of unresolved conflicts.".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {}
                }),
            },
            ToolDefinition {
                name: "merge_entities".into(),
                description: "Merge two entities (move all observations + relations from one into the other, delete the source). Use to resolve duplicates.".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "from": { "type": "string", "description": "Source entity name to merge FROM" },
                        "into": { "type": "string", "description": "Target entity name to merge INTO" }
                    },
                    "required": ["from", "into"]
                }),
            },
            ToolDefinition {
                name: "consolidate".into(),
                description: "[REPLACES manual session-end protocol] End-of-session consolidation. Saves current session state, detects new conflicts, and returns a summary for next session's load_memory_context.".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "sessionId": { "type": "string", "description": "Optional session identifier" },
                        "entitiesReviewed": { "type": "array", "items": { "type": "string" }, "description": "Entity names touched this session" },
                        "skillsReviewed": { "type": "array", "items": { "type": "string" }, "description": "Skill names used this session" },
                        "summary": { "type": "string", "description": "What was accomplished this session" }
                    }
                }),
            },
            ToolDefinition {
                name: "stats".into(),
                description: "Get memory system statistics (entity count, skill count, conflicts, etc.)".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {}
                }),
            },
        ]
    }

    fn load_memory_context(storage: &Mutex<Storage>) -> Result<Value, String> {
        let store = storage.lock().map_err(|e| format!("Lock error: {}", e))?;

        // 1. Get latest session context
        let last_session = store.get_latest_session_context().map_err(|e| format!("DB error: {}", e))?;

        // 2. Get all entities (project knowledge)
        let entities = store.list_entities(None).map_err(|e| format!("DB error: {}", e))?;

        // 3. Get all skills
        let skills = store.list_skills(None).map_err(|e| format!("DB error: {}", e))?;

        // 4. Check for unresolved conflicts
        let conflicts = store.detect_conflicts().map_err(|e| format!("DB error: {}", e))?;

        // Build the context summary
        let entity_summary: Vec<Value> = entities.iter().map(|e| {
            serde_json::json!({
                "name": e.name,
                "type": e.entity_type,
                "observations_count": e.observations.len(),
                "last_updated": e.updated_at
            })
        }).collect();

        let skill_summary: Vec<Value> = skills.iter().map(|s| {
            serde_json::json!({
                "name": s.name,
                "confidence": s.confidence,
                "tags": s.tags
            })
        }).collect();

        let conflict_summary: Vec<Value> = conflicts.iter().map(|c| {
            serde_json::json!({
                "entity": c.entity_name,
                "a": c.observation_a,
                "b": c.observation_b,
                "reason": c.reason
            })
        }).collect();

        Ok(serde_json::json!({
            "context": {
                "last_session": last_session.map(|s| serde_json::json!({
                    "session_id": s.session_id,
                    "summary": s.summary,
                    "saved_at": s.saved_at,
                    "entities_reviewed": s.entities_reviewed,
                    "skills_reviewed": s.skills_reviewed
                })),
                "entities": entity_summary,
                "skills": skill_summary,
                "unresolved_conflicts": conflict_summary,
                "stats": {
                    "entities_count": entities.len(),
                    "skills_count": skills.len(),
                    "unresolved_conflicts_count": conflicts.len()
                }
            },
            "message": "Memory context loaded. Review the entities and skills above before starting work. Run detect_conflicts() if you need detailed conflict info."
        }))
    }

    fn save_fact(storage: &Mutex<Storage>, args: &Value) -> Result<Value, String> {
        let name = args["name"].as_str().ok_or("Missing required field: name")?;
        let entity_type = args["entityType"].as_str().unwrap_or("concept");
        let observations: Vec<String> = args["observations"]
            .as_array()
            .ok_or("Missing required field: observations")?
            .iter()
            .filter_map(|v| v.as_str().map(String::from))
            .collect();

        if observations.is_empty() {
            return Err("observations must contain at least one item".to_string());
        }

        let store = storage.lock().map_err(|e| format!("Lock error: {}", e))?;
        let (id, created) = store
            .create_entity(name, entity_type, observations)
            .map_err(|e| format!("DB error: {}", e))?;

        Ok(serde_json::json!({
            "id": id,
            "name": name,
            "action": if created { "created" } else { "updated (dedup matched existing)" }
        }))
    }

    fn edit_fact(storage: &Mutex<Storage>, args: &Value) -> Result<Value, String> {
        let name = args["name"].as_str().ok_or("Missing required field: name")?;
        let new_name = args["newName"].as_str();
        let new_type = args["entityType"].as_str();
        let add_obs: Vec<String> = args["addObservations"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_default();
        let forget_obs: Vec<String> = args["forgetObservations"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_default();

        let store = storage.lock().map_err(|e| format!("Lock error: {}", e))?;

        if new_name.is_some() || new_type.is_some() {
            store.update_entity(name, new_name, new_type)
                .map_err(|e| format!("DB error: {}", e))?;
        }

        let target_name = new_name.unwrap_or(name);
        for obs in &add_obs {
            let entity = store.find_entity(target_name)
                .map_err(|e| format!("DB error: {}", e))?
                .ok_or_else(|| format!("Entity '{}' not found", target_name))?;
            if !entity.observations.contains(obs) {
                store.add_observation(entity.id, obs)
                    .map_err(|e| format!("DB error: {}", e))?;
            }
        }

        for obs in &forget_obs {
            store.delete_observation(target_name, obs)
                .map_err(|e| format!("DB error: {}", e))?;
        }

        let updated = store.find_entity(target_name)
            .map_err(|e| format!("DB error: {}", e))?;

        Ok(serde_json::json!({
            "status": "updated",
            "name": target_name,
            "entity": updated
        }))
    }

    fn delete_fact(storage: &Mutex<Storage>, args: &Value) -> Result<Value, String> {
        let name = args["name"].as_str().ok_or("Missing required field: name")?;
        let store = storage.lock().map_err(|e| format!("Lock error: {}", e))?;
        let deleted = store.delete_entity(name).map_err(|e| format!("DB error: {}", e))?;
        Ok(serde_json::json!({
            "status": if deleted { "deleted" } else { "not_found" },
            "name": name
        }))
    }

    fn retain(storage: &Mutex<Storage>, args: &Value) -> Result<Value, String> {
        let facts = args["facts"].as_array().ok_or("Missing required field: facts")?;
        let store = storage.lock().map_err(|e| format!("Lock error: {}", e))?;

        let mut results = Vec::new();
        for fact in facts {
            let fname = fact["name"].as_str().unwrap_or("unnamed");
            let etype = fact["entityType"].as_str().unwrap_or("concept");
            let obs: Vec<String> = fact["observations"]
                .as_array()
                .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
                .unwrap_or_default();

            if obs.is_empty() {
                results.push(serde_json::json!({
                    "name": fname, "status": "skipped", "reason": "no observations"
                }));
                continue;
            }

            match store.create_entity(fname, etype, obs) {
                Ok((id, created)) => {
                    results.push(serde_json::json!({
                        "id": id,
                        "name": fname,
                        "action": if created { "created" } else { "updated" }
                    }));
                }
                Err(e) => {
                    results.push(serde_json::json!({
                        "name": fname, "status": "error", "reason": e.to_string()
                    }));
                }
            }
        }

        Ok(serde_json::json!({
            "results": results,
            "count": results.len(),
            "message": format!("Retained {} fact(s). Run consolidate() at session end.", results.len())
        }))
    }

    fn recall(storage: &Mutex<Storage>, args: &Value) -> Result<Value, String> {
        let query = args["query"].as_str().ok_or("Missing required field: query")?;
        let limit = args["limit"].as_u64().unwrap_or(10) as usize;
        let store = storage.lock().map_err(|e| format!("Lock error: {}", e))?;

        let entities = store.search_entities(query).map_err(|e| format!("DB error: {}", e))?;
        let skills = store.list_skills(Some(query)).map_err(|e| format!("DB error: {}", e))?;

        let query_lower = query.to_lowercase();
        let mut scored_entities: Vec<serde_json::Value> = entities.into_iter().map(|e| {
            let name_match = e.name.to_lowercase().contains(&query_lower) as u32;
            let type_match = e.entity_type.to_lowercase().contains(&query_lower) as u32;
            let obs_matches = e.observations.iter()
                .filter(|o| o.to_lowercase().contains(&query_lower))
                .count() as u32;
            let score = (name_match * 10 + type_match * 5 + obs_matches) as f64 / 10.0;
            serde_json::json!({
                "type": "entity",
                "name": e.name,
                "entity_type": e.entity_type,
                "observations": e.observations,
                "relevance_score": score
            })
        }).collect();
        scored_entities.sort_by(|a, b| {
            b["relevance_score"].as_f64().unwrap_or(0.0)
                .partial_cmp(&a["relevance_score"].as_f64().unwrap_or(0.0))
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let scored_skills: Vec<serde_json::Value> = skills.into_iter().map(|s| {
            let name_match = s.name.to_lowercase().contains(&query_lower) as u32;
            let desc_match = s.description.to_lowercase().contains(&query_lower) as u32;
            let tag_matches = s.tags.iter()
                .filter(|t| t.to_lowercase().contains(&query_lower))
                .count() as u32;
            let step_matches = s.steps.iter()
                .filter(|st| st.to_lowercase().contains(&query_lower))
                .count() as u32;
            let score = (name_match * 10 + desc_match * 5 + tag_matches * 3 + step_matches) as f64 / 10.0;
            serde_json::json!({
                "type": "skill",
                "name": s.name,
                "description": s.description,
                "tags": s.tags,
                "confidence": s.confidence,
                "relevance_score": score
            })
        }).collect();

        let all_results: Vec<serde_json::Value> = scored_entities.into_iter()
            .chain(scored_skills.into_iter())
            .take(limit)
            .collect();

        Ok(serde_json::json!({
            "results": all_results,
            "count": all_results.len(),
            "query": query
        }))
    }

    fn save_skill(storage: &Mutex<Storage>, args: &Value) -> Result<Value, String> {
        let name = args["name"].as_str().ok_or("Missing required field: name")?;
        let description = args["description"].as_str().unwrap_or("");
        let steps: Vec<String> = args["steps"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_default();
        let gotchas: Vec<String> = args["gotchas"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_default();
        let confidence = args["confidence"].as_f64().unwrap_or(0.5);
        let tags: Vec<String> = args["tags"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_default();

        let store = storage.lock().map_err(|e| format!("Lock error: {}", e))?;
        let (id, created) = store
            .create_skill(name, description, steps, gotchas, confidence, tags)
            .map_err(|e| format!("DB error: {}", e))?;

        Ok(serde_json::json!({
            "id": id,
            "name": name,
            "action": if created { "created" } else { "updated" }
        }))
    }

    fn search(storage: &Mutex<Storage>, args: &Value) -> Result<Value, String> {
        let query = args["query"].as_str().ok_or("Missing required field: query")?;
        let store = storage.lock().map_err(|e| format!("Lock error: {}", e))?;

        let entities = store.search_entities(query).map_err(|e| format!("DB error: {}", e))?;
        let skills = store.list_skills(Some(query)).map_err(|e| format!("DB error: {}", e))?;

        Ok(serde_json::json!({
            "entities": entities,
            "skills": skills,
            "results_count": entities.len() + skills.len()
        }))
    }

    fn list_entities(storage: &Mutex<Storage>, args: &Value) -> Result<Value, String> {
        let entity_type = args["entityType"].as_str();
        let store = storage.lock().map_err(|e| format!("Lock error: {}", e))?;
        let entities = store.list_entities(entity_type).map_err(|e| format!("DB error: {}", e))?;
        Ok(serde_json::json!({ "entities": entities, "count": entities.len() }))
    }

    fn list_skills(storage: &Mutex<Storage>, args: &Value) -> Result<Value, String> {
        let keyword = args["keyword"].as_str();
        let store = storage.lock().map_err(|e| format!("Lock error: {}", e))?;
        let skills = store.list_skills(keyword).map_err(|e| format!("DB error: {}", e))?;
        Ok(serde_json::json!({ "skills": skills, "count": skills.len() }))
    }

    fn create_relation(storage: &Mutex<Storage>, args: &Value) -> Result<Value, String> {
        let from = args["from"].as_str().ok_or("Missing required field: from")?;
        let to = args["to"].as_str().ok_or("Missing required field: to")?;
        let relation_type = args["relationType"].as_str().unwrap_or("related_to");
        let store = storage.lock().map_err(|e| format!("Lock error: {}", e))?;
        store
            .create_relation(from, to, relation_type)
            .map_err(|e| format!("DB error: {}", e))?;
        Ok(serde_json::json!({ "status": "created", "from": from, "to": to, "type": relation_type }))
    }

    fn read_graph(storage: &Mutex<Storage>) -> Result<Value, String> {
        let store = storage.lock().map_err(|e| format!("Lock error: {}", e))?;
        let relations = store.read_graph().map_err(|e| format!("DB error: {}", e))?;
        Ok(serde_json::json!({ "relations": relations, "count": relations.len() }))
    }

    fn detect_conflicts(storage: &Mutex<Storage>) -> Result<Value, String> {
        let store = storage.lock().map_err(|e| format!("Lock error: {}", e))?;
        let conflicts = store.detect_conflicts().map_err(|e| format!("DB error: {}", e))?;
        Ok(serde_json::json!({
            "conflicts": conflicts,
            "count": conflicts.len(),
            "message": if conflicts.is_empty() {
                "No conflicts detected. Knowledge graph is consistent."
            } else {
                "Conflicts found. Use merge_entities or update observations to resolve."
            }
        }))
    }

    fn merge_entities(storage: &Mutex<Storage>, args: &Value) -> Result<Value, String> {
        let from = args["from"].as_str().ok_or("Missing required field: from")?;
        let into = args["into"].as_str().ok_or("Missing required field: into")?;
        let store = storage.lock().map_err(|e| format!("Lock error: {}", e))?;
        let result = store.merge_entities(from, into).map_err(|e| format!("DB error: {}", e))?;
        Ok(serde_json::json!({ "result": result }))
    }

    fn consolidate(storage: &Mutex<Storage>, args: &Value) -> Result<Value, String> {
        let session_id = args["sessionId"].as_str().unwrap_or("unknown");
        let entities_reviewed: Vec<String> = args["entitiesReviewed"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_default();
        let skills_reviewed: Vec<String> = args["skillsReviewed"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_default();
        let summary = args["summary"].as_str().unwrap_or("");

        let store = storage.lock().map_err(|e| format!("Lock error: {}", e))?;

        // Save session context
        store
            .save_session_context(session_id, entities_reviewed, skills_reviewed, summary)
            .map_err(|e| format!("DB error: {}", e))?;

        // Check for conflicts (any new observations that contradict)
        let conflicts = store.detect_conflicts().map_err(|e| format!("DB error: {}", e))?;

        let conflict_warning = if conflicts.is_empty() {
            "✓ No contradictions detected.".to_string()
        } else {
            format!("⚠ {} unresolved conflict(s) found. Run detect_conflicts() to review.", conflicts.len())
        };

        Ok(serde_json::json!({
            "status": "consolidated",
            "session_id": session_id,
            "summary": summary,
            "conflict_check": conflict_warning,
            "next_session": "Run load_memory_context() at next session start to restore context."
        }))
    }

    fn stats(storage: &Mutex<Storage>) -> Result<Value, String> {
        let store = storage.lock().map_err(|e| format!("Lock error: {}", e))?;
        let stats = store.get_stats().map_err(|e| format!("DB error: {}", e))?;
        Ok(stats)
    }
}
