/// MCP JSON-RPC 2.0 protocol types and message handler.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::OnceLock;

/// Global project directory path, set once at startup.
static PROJECT_DIR: OnceLock<PathBuf> = OnceLock::new();

pub fn set_project_dir(dir: PathBuf) {
    let _ = PROJECT_DIR.set(dir);
}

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
            "evolve" => evolve(stores, args),
            "evolution_history" => evolution_history(stores),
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
            ToolDefinition {
                name: "evolve".into(),
                description: "[v0.5] Propose or apply self-evolution changes to SKILL.md. In 'suggest' mode, logs the suggestion. In 'apply' mode, writes changes to SKILL.md so the agent's behavior updates next session. Use this at session end to evolve based on usage patterns.".into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "changes": {
                            "type": "array",
                            "items": {
                                "type": "object",
                                "properties": {
                                    "action": { "type": "string", "description": "'update_section': replace a ## section body | 'add_rule': append a rule | 'replace_frontmatter_desc': update the skill description" },
                                    "section": { "type": "string", "description": "Section heading (e.g. 'Auto Behaviors', 'Important Rules') — required for update_section" },
                                    "content": { "type": "string", "description": "New content for the section (update_section) or description string (replace_frontmatter_desc)" }
                                },
                                "required": ["action", "content"]
                            },
                            "description": "List of evolution changes to apply or suggest"
                        },
                        "reason": { "type": "string", "description": "Why this evolution is needed — used for audit trail" },
                        "mode": { "type": "string", "description": "'suggest' (default, just log) or 'apply' (write to SKILL.md)", "default": "suggest" }
                    },
                    "required": ["changes"]
                }),
            },
            ToolDefinition {
                name: "evolution_history".into(),
                description: "[v0.5] View the evolution history — past suggestions and applied changes to SKILL.md.".into(),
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

    // ── Evolution (v0.5) ──

    fn evolve(stores: &Mutex<StorageSet>, args: &Value) -> Result<Value, String> {
        let changes = args["changes"].as_array().ok_or("Missing required field: changes")?;
        let mode = args.get("mode").and_then(|v| v.as_str()).unwrap_or("suggest");
        let reason = args.get("reason").and_then(|v| v.as_str()).unwrap_or("");

        if changes.is_empty() {
            return Err("changes must contain at least one item".to_string());
        }

        let s = stores.lock().map_err(|e| format!("Lock error: {}", e))?;
        let mut applied_results = Vec::new();
        let mut skill_updated = false;

        if mode == "apply" {
            let project_dir = PROJECT_DIR.get().ok_or("Project directory not set. Start memory-unified with --project-dir <path>")?;
            let skill_path = project_dir.join("SKILL.md");

            let content = std::fs::read_to_string(&skill_path)
                .map_err(|e| format!("Failed to read SKILL.md: {}", e))?;
            let mut new_content = content;

            for change in changes {
                let action = change["action"].as_str().unwrap_or("");
                let section = change["section"].as_str().unwrap_or("");
                let change_content = change["content"].as_str().unwrap_or("");

                match action {
                    "update_section" => {
                        if section.is_empty() {
                            applied_results.push(serde_json::json!({"action": "update_section", "status": "skipped", "reason": "section required"}));
                            continue;
                        }
                        new_content = update_markdown_section(&new_content, section, change_content);
                        skill_updated = true;
                        applied_results.push(serde_json::json!({"action": "update_section", "section": section, "status": "applied"}));
                    }
                    "add_rule" => {
                        let rule_line = format!("- **{}**\n", change_content.trim_end_matches('.'));
                        let section_content = extract_section(&new_content, "Important Rules");
                        if section_content.contains(change_content.trim()) {
                            applied_results.push(serde_json::json!({"action": "add_rule", "status": "skipped", "reason": "rule already exists"}));
                        } else {
                            new_content = update_markdown_section(&new_content, "Important Rules", &format!("{}\n{}", section_content.trim(), rule_line));
                            skill_updated = true;
                            applied_results.push(serde_json::json!({"action": "add_rule", "content": change_content, "status": "applied"}));
                        }
                    }
                    "replace_frontmatter_desc" => {
                        if let Some(desc_start) = new_content.find("description: \"") {
                            let after_desc = &new_content[desc_start + 14..];
                            if let Some(desc_end) = after_desc.find('"') {
                                let before = &new_content[..desc_start + 14];
                                let after = &new_content[desc_start + 14 + desc_end..];
                                new_content = format!("{}{}{}", before, change_content, after);
                                skill_updated = true;
                                applied_results.push(serde_json::json!({"action": "replace_frontmatter_desc", "status": "applied"}));
                            }
                        }
                    }
                    _ => {
                        applied_results.push(serde_json::json!({"action": action, "status": "skipped", "reason": "unknown action"}));
                    }
                }
            }

            if skill_updated {
                std::fs::write(&skill_path, &new_content)
                    .map_err(|e| format!("Failed to write SKILL.md: {}", e))?;
            }
        }

        // Log each change to evolution history
        let mut evo_ids = Vec::new();
        for change in changes {
            let change_json = serde_json::to_string(change).unwrap_or_default();
            let evo_reason = if reason.is_empty() {
                change["reason"].as_str().unwrap_or("no reason given")
            } else {
                reason
            };
            let id = s.project.log_evolution(&change_json, evo_reason, mode, mode == "apply")
                .map_err(|e| format!("DB error: {}", e))?;
            evo_ids.push(id);
        }

        Ok(serde_json::json!({
            "evolution_ids": evo_ids,
            "mode": mode,
            "applied": skill_updated,
            "changes": applied_results,
            "message": if mode == "apply" {
                if skill_updated { format!("Applied {} change(s) to SKILL.md. Changes take effect next session.", applied_results.len()) }
                else { "No changes were applied to SKILL.md.".to_string() }
            } else {
                format!("Logged {} suggestion(s). Call with mode='apply' to write to SKILL.md.", evo_ids.len())
            }
        }))
    }

    fn evolution_history(stores: &Mutex<StorageSet>) -> Result<Value, String> {
        let s = stores.lock().map_err(|e| format!("Lock error: {}", e))?;
        let history = s.project.get_evolution_history().map_err(|e| format!("DB error: {}", e))?;
        Ok(serde_json::json!({
            "history": history,
            "count": history.len()
        }))
    }

    /// Update a ##-level markdown section by heading name.
    /// Finds the heading and replaces its body while preserving the heading line.
    fn update_markdown_section(content: &str, heading: &str, new_body: &str) -> String {
        let heading_marker = format!("\n## {}", heading);
        // Also try without leading \n (for first section)
        let alt_heading_marker = format!("## {}", heading);

        let start = if content.contains(&heading_marker) {
            content.find(&heading_marker)
        } else if content.starts_with(&alt_heading_marker) {
            Some(0usize)
        } else {
            None
        };

        match start {
            Some(pos) => {
                // Find end of heading line
                let after_heading = content[pos..].find('\n').map(|p| pos + p).unwrap_or(content.len());
                let rest_start = after_heading;
                let rest = &content[rest_start..];

                // Find next ## heading
                let next_section = rest.find("\n## ").map(|p| rest_start + p);

                let formatted = format!("\n\n{}\n\n", new_body.trim());

                match next_section {
                    Some(end) => {
                        let mut result = String::with_capacity(content.len() + formatted.len());
                        result.push_str(&content[..=after_heading]); // keep heading line
                        result.push_str(&formatted);
                        result.push_str(&content[end..]);
                        result
                    }
                    None => {
                        // Last section — replace to end
                        let mut result = String::with_capacity(content.len() + formatted.len());
                        result.push_str(&content[..=after_heading]);
                        result.push_str(&formatted);
                        result
                    }
                }
            }
            None => {
                // Heading not found — append at end
                format!("{}\n\n## {}\n\n{}\n", content.trim(), heading, new_body.trim())
            }
        }
    }

    /// Extract the body of a ##-level section (for inspection).
    fn extract_section<'a>(content: &'a str, heading: &'a str) -> &'a str {
        let heading_marker = format!("\n## {}", heading);
        let start = content.find(&heading_marker)
            .or_else(|| if content.starts_with(&format!("## {}", heading)) { Some(0) } else { None });

        match start {
            Some(pos) => {
                let after_heading = content[pos..].find('\n').map(|p| pos + p).unwrap_or(content.len());
                let rest = &content[after_heading..];
                let next = rest.find("\n## ").unwrap_or(rest.len());
                rest[..next].trim()
            }
            None => "",
        }
    }
}
