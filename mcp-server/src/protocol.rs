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
    use crate::storage::StorageSet;
    use std::sync::Mutex;

    pub fn handle_call(
        stores: &Mutex<StorageSet>,
        tool_name: &str,
        args: &Value,
    ) -> Result<Value, String> {
        match tool_name {
            "load_memory_context" => load_memory_context(stores),
            "save_fact" => save_fact(stores, args),
            "edit_fact" => edit_fact(stores, args),
            "delete_fact" => delete_fact(stores, args),
            "save_skill" => save_skill(stores, args),
            "retain" => retain(stores, args),
            "recall" => recall(stores, args),
            "search" => search(stores, args),
            "list_entities" => list_entities(stores, args),
            "list_skills" => list_skills(stores, args),
            "create_relation" => create_relation(stores, args),
            "read_graph" => read_graph(stores),
            "detect_conflicts" => detect_conflicts(stores),
            "merge_entities" => merge_entities(stores, args),
            "consolidate" => consolidate(stores, args),
            "stats" => stats(stores),
            "diagnose" => diagnose(stores),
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
                description: "[v0.3] Save a fact to the knowledge graph. Automatically deduplicates by normalized name. Supports scope: 'project' (default, project-specific knowledge) or 'user' (cross-project user profile).".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "name": { "type": "string", "description": "Entity name (unique identifier)" },
                        "entityType": { "type": "string", "description": "Type: service | concept | convention | decision | preference | person | organization | tool | bug", "default": "concept" },
                        "observations": { "type": "array", "items": { "type": "string" }, "description": "Atomic facts about this entity" },
                        "scope": { "type": "string", "description": "Storage scope: 'project' (default) or 'user' (cross-project profile)", "default": "project" }
                    },
                    "required": ["name", "observations"]
                }),
            },
            ToolDefinition {
                name: "edit_fact".into(),
                description: "[v0.3] Edit an existing entity: rename it, change its type, or add/remove observations.".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "name": { "type": "string", "description": "Current entity name" },
                        "newName": { "type": "string", "description": "Optional new name (rename)" },
                        "entityType": { "type": "string", "description": "Optional new entity type" },
                        "addObservations": { "type": "array", "items": { "type": "string" }, "description": "Optional observations to add" },
                        "forgetObservations": { "type": "array", "items": { "type": "string" }, "description": "Optional observations to remove" },
                        "scope": { "type": "string", "description": "Storage scope: 'project' (default) or 'user'", "default": "project" }
                    },
                    "required": ["name"]
                }),
            },
            ToolDefinition {
                name: "delete_fact".into(),
                description: "[v0.3] Permanently delete an entity and all its observations.".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "name": { "type": "string", "description": "Entity name to delete" },
                        "scope": { "type": "string", "description": "Storage scope: 'project' (default) or 'user'", "default": "project" }
                    },
                    "required": ["name"]
                }),
            },
            ToolDefinition {
                name: "retain".into(),
                description: "[Auto memory extraction] Batch-save multiple facts at once. Supports scope: 'project' (default) or 'user' (cross-project profile). Call periodically during a session to persist knowledge.".into(),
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
                        },
                        "scope": { "type": "string", "description": "Storage scope: 'project' (default) or 'user'", "default": "project" }
                    },
                    "required": ["facts"]
                }),
            },
            ToolDefinition {
                name: "recall".into(),
                description: "[Enhanced search] Search entities and skills with scoring/ranking. Scope: 'project' (default), 'user', or 'all' (both).".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "query": { "type": "string", "description": "Search query" },
                        "limit": { "type": "number", "description": "Max results (default 10)", "default": 10 },
                        "scope": { "type": "string", "description": "Scope: 'project' (default), 'user', or 'all'", "default": "project" }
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
                description: "Unified search across entities and skills. Scope: 'project' (default), 'user', or 'all'.".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "query": { "type": "string", "description": "Search query" },
                        "scope": { "type": "string", "description": "Scope: 'project' (default), 'user', or 'all'", "default": "project" }
                    },
                    "required": ["query"]
                }),
            },
            ToolDefinition {
                name: "list_entities".into(),
                description: "List all entities, optionally filtered by type. Scope: 'project' (default), 'user', or 'all'.".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "entityType": { "type": "string", "description": "Optional type filter" },
                        "scope": { "type": "string", "description": "Scope: 'project' (default), 'user', or 'all'", "default": "project" }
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
                name: "diagnose".into(),
                description: "[v0.4] Run a health check on both user and project databases. Reports reachability, stats, and overall status.".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {}
                }),
            },
            ToolDefinition {
                name: "stats".into(),
                description: "[v0.4] Get memory system statistics aggregated across both user and project scopes.".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {}
                }),
            },
        ]
    }

    fn load_memory_context(stores: &Mutex<StorageSet>) -> Result<Value, String> {
        let s = stores.lock().map_err(|e| format!("Lock error: {}", e))?;

        // 1. Get user profile entities (cross-project user preferences)
        let user_entities = s.user.list_entities(None).map_err(|e| format!("DB error: {}", e))?;

        // 2. Get latest session context (project scope)
        let last_session = s.project.get_latest_session_context().map_err(|e| format!("DB error: {}", e))?;

        // 3. Get project entities
        let project_entities = s.project.list_entities(None).map_err(|e| format!("DB error: {}", e))?;

        // 4. Get all skills
        let skills = s.project.list_skills(None).map_err(|e| format!("DB error: {}", e))?;

        // 5. Check for unresolved conflicts
        let conflicts = s.project.detect_conflicts().map_err(|e| format!("DB error: {}", e))?;

        // Build the context summary
        let user_profile: Vec<Value> = user_entities.iter().map(|e| {
            serde_json::json!({
                "name": e.name,
                "type": e.entity_type,
                "observations": e.observations,
                "last_updated": e.updated_at
            })
        }).collect();

        let entity_summary: Vec<Value> = project_entities.iter().map(|e| {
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
                "user_profile": user_profile,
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
                    "user_entities_count": user_entities.len(),
                    "entities_count": project_entities.len(),
                    "skills_count": skills.len(),
                    "unresolved_conflicts_count": conflicts.len()
                }
            },
            "message": "Memory context loaded. User profile and project memory merged. Review before starting work."
        }))
    }

    fn save_fact(stores: &Mutex<StorageSet>, args: &Value) -> Result<Value, String> {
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

        let scope = args.get("scope").and_then(|v| v.as_str()).unwrap_or("project");
        let s = stores.lock().map_err(|e| format!("Lock error: {}", e))?;
        let store = if scope == "user" { &s.user } else { &s.project };
        let (id, created) = store
            .create_entity(name, entity_type, observations)
            .map_err(|e| format!("DB error: {}", e))?;

        Ok(serde_json::json!({
            "id": id,
            "name": name,
            "scope": scope,
            "action": if created { "created" } else { "updated (dedup matched existing)" }
        }))
    }

    fn edit_fact(stores: &Mutex<StorageSet>, args: &Value) -> Result<Value, String> {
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

        let scope = args.get("scope").and_then(|v| v.as_str()).unwrap_or("project");
        let s = stores.lock().map_err(|e| format!("Lock error: {}", e))?;
        let store = if scope == "user" { &s.user } else { &s.project };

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
            "scope": scope,
            "entity": updated
        }))
    }

    fn delete_fact(stores: &Mutex<StorageSet>, args: &Value) -> Result<Value, String> {
        let name = args["name"].as_str().ok_or("Missing required field: name")?;
        let scope = args.get("scope").and_then(|v| v.as_str()).unwrap_or("project");
        let s = stores.lock().map_err(|e| format!("Lock error: {}", e))?;
        let store = if scope == "user" { &s.user } else { &s.project };
        let deleted = store.delete_entity(name).map_err(|e| format!("DB error: {}", e))?;
        Ok(serde_json::json!({
            "status": if deleted { "deleted" } else { "not_found" },
            "name": name,
            "scope": scope
        }))
    }

    fn retain(stores: &Mutex<StorageSet>, args: &Value) -> Result<Value, String> {
        let facts = args["facts"].as_array().ok_or("Missing required field: facts")?;
        let scope = args.get("scope").and_then(|v| v.as_str()).unwrap_or("project");
        let s = stores.lock().map_err(|e| format!("Lock error: {}", e))?;
        let store = if scope == "user" { &s.user } else { &s.project };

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
            "scope": scope,
            "count": results.len(),
            "message": format!("Retained {} fact(s) in {} scope. Run consolidate() at session end.", results.len(), scope)
        }))
    }

    fn recall(stores: &Mutex<StorageSet>, args: &Value) -> Result<Value, String> {
        let query = args["query"].as_str().ok_or("Missing required field: query")?;
        let limit = args["limit"].as_u64().unwrap_or(10) as usize;
        let scope = args.get("scope").and_then(|v| v.as_str()).unwrap_or("project");
        let s = stores.lock().map_err(|e| format!("Lock error: {}", e))?;

        // Search entities from relevant scope(s)
        let entities = match scope {
            "all" => {
                let mut e = s.user.search_entities(query).map_err(|e| format!("DB error: {}", e))?;
                e.extend(s.project.search_entities(query).map_err(|e| format!("DB error: {}", e))?);
                e
            }
            "user" => s.user.search_entities(query).map_err(|e| format!("DB error: {}", e))?,
            _ => s.project.search_entities(query).map_err(|e| format!("DB error: {}", e))?,
        };

        // Skills are always project-scoped
        let skills = s.project.list_skills(Some(query)).map_err(|e| format!("DB error: {}", e))?;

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
            "query": query,
            "scope": scope
        }))
    }

    fn save_skill(stores: &Mutex<StorageSet>, args: &Value) -> Result<Value, String> {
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

        let s = stores.lock().map_err(|e| format!("Lock error: {}", e))?;
        let (id, created) = s.project
            .create_skill(name, description, steps, gotchas, confidence, tags)
            .map_err(|e| format!("DB error: {}", e))?;

        Ok(serde_json::json!({
            "id": id,
            "name": name,
            "action": if created { "created" } else { "updated" }
        }))
    }

    fn search(stores: &Mutex<StorageSet>, args: &Value) -> Result<Value, String> {
        let query = args["query"].as_str().ok_or("Missing required field: query")?;
        let scope = args.get("scope").and_then(|v| v.as_str()).unwrap_or("project");
        let s = stores.lock().map_err(|e| format!("Lock error: {}", e))?;

        let entities = match scope {
            "all" => {
                let mut e = s.user.search_entities(query).map_err(|e| format!("DB error: {}", e))?;
                e.extend(s.project.search_entities(query).map_err(|e| format!("DB error: {}", e))?);
                e
            }
            "user" => s.user.search_entities(query).map_err(|e| format!("DB error: {}", e))?,
            _ => s.project.search_entities(query).map_err(|e| format!("DB error: {}", e))?,
        };
        let skills = s.project.list_skills(Some(query)).map_err(|e| format!("DB error: {}", e))?;

        Ok(serde_json::json!({
            "entities": entities,
            "skills": skills,
            "scope": scope,
            "results_count": entities.len() + skills.len()
        }))
    }

    fn list_entities(stores: &Mutex<StorageSet>, args: &Value) -> Result<Value, String> {
        let entity_type = args["entityType"].as_str();
        let scope = args.get("scope").and_then(|v| v.as_str()).unwrap_or("project");
        let s = stores.lock().map_err(|e| format!("Lock error: {}", e))?;

        let entities = match scope {
            "all" => {
                let mut e = s.user.list_entities(entity_type).map_err(|e| format!("DB error: {}", e))?;
                e.extend(s.project.list_entities(entity_type).map_err(|e| format!("DB error: {}", e))?);
                e
            }
            "user" => s.user.list_entities(entity_type).map_err(|e| format!("DB error: {}", e))?,
            _ => s.project.list_entities(entity_type).map_err(|e| format!("DB error: {}", e))?,
        };

        Ok(serde_json::json!({ "entities": entities, "scope": scope, "count": entities.len() }))
    }

    fn list_skills(stores: &Mutex<StorageSet>, args: &Value) -> Result<Value, String> {
        let keyword = args["keyword"].as_str();
        let s = stores.lock().map_err(|e| format!("Lock error: {}", e))?;
        let skills = s.project.list_skills(keyword).map_err(|e| format!("DB error: {}", e))?;
        Ok(serde_json::json!({ "skills": skills, "count": skills.len() }))
    }

    fn create_relation(stores: &Mutex<StorageSet>, args: &Value) -> Result<Value, String> {
        let from = args["from"].as_str().ok_or("Missing required field: from")?;
        let to = args["to"].as_str().ok_or("Missing required field: to")?;
        let relation_type = args["relationType"].as_str().unwrap_or("related_to");
        let s = stores.lock().map_err(|e| format!("Lock error: {}", e))?;
        s.project
            .create_relation(from, to, relation_type)
            .map_err(|e| format!("DB error: {}", e))?;
        Ok(serde_json::json!({ "status": "created", "from": from, "to": to, "type": relation_type }))
    }

    fn read_graph(stores: &Mutex<StorageSet>) -> Result<Value, String> {
        let s = stores.lock().map_err(|e| format!("Lock error: {}", e))?;
        let relations = s.project.read_graph().map_err(|e| format!("DB error: {}", e))?;
        Ok(serde_json::json!({ "relations": relations, "count": relations.len() }))
    }

    fn detect_conflicts(stores: &Mutex<StorageSet>) -> Result<Value, String> {
        let s = stores.lock().map_err(|e| format!("Lock error: {}", e))?;
        let conflicts = s.project.detect_conflicts().map_err(|e| format!("DB error: {}", e))?;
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

    fn merge_entities(stores: &Mutex<StorageSet>, args: &Value) -> Result<Value, String> {
        let from = args["from"].as_str().ok_or("Missing required field: from")?;
        let into = args["into"].as_str().ok_or("Missing required field: into")?;
        let s = stores.lock().map_err(|e| format!("Lock error: {}", e))?;
        let result = s.project.merge_entities(from, into).map_err(|e| format!("DB error: {}", e))?;
        Ok(serde_json::json!({ "result": result }))
    }

    fn consolidate(stores: &Mutex<StorageSet>, args: &Value) -> Result<Value, String> {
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

        let s = stores.lock().map_err(|e| format!("Lock error: {}", e))?;

        s.project
            .save_session_context(session_id, entities_reviewed, skills_reviewed, summary)
            .map_err(|e| format!("DB error: {}", e))?;

        let conflicts = s.project.detect_conflicts().map_err(|e| format!("DB error: {}", e))?;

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

    fn stats(stores: &Mutex<StorageSet>) -> Result<Value, String> {
        let s = stores.lock().map_err(|e| format!("Lock error: {}", e))?;
        let stats = s.get_aggregate_stats().map_err(|e| format!("DB error: {}", e))?;
        Ok(stats)
    }

    fn diagnose(stores: &Mutex<StorageSet>) -> Result<Value, String> {
        let s = stores.lock().map_err(|e| format!("Lock error: {}", e))?;
        let result = s.diagnose().map_err(|e| format!("DB error: {}", e))?;
        Ok(result)
    }
}
