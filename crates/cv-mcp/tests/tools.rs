use cv_core::Project;
use cv_mcp::{handle, tools};
use serde_json::{Value, json};

fn rpc(project: &mut Project, message: Value) -> Value {
    serde_json::from_str(&handle(project, &message.to_string()).expect("a reply")).expect("json")
}

#[test]
fn tool_names_are_valid_for_every_client() {
    // MCP clients and model APIs accept only [A-Za-z0-9_-], up to 64 characters.
    for t in tools() {
        assert!(t.name.len() <= 64 && t.name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'), "{}", t.name);
        assert_eq!(t.schema["type"], "object", "{}", t.name);
    }
}

#[test]
fn initialize_list_and_call_over_json_rpc() {
    let mut p = Project::example();
    let init = rpc(&mut p, json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "t", "version": "1"}}}));
    assert_eq!(init["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(init["result"]["serverInfo"]["name"], "cvbuilder");
    assert!(handle(&mut p, &json!({"jsonrpc": "2.0", "method": "notifications/initialized"}).to_string()).is_none());
    let unknown_version = rpc(&mut p, json!({"jsonrpc": "2.0", "id": 9, "method": "initialize", "params": {"protocolVersion": "1999-01-01"}}));
    assert_eq!(unknown_version["result"]["protocolVersion"], "2025-06-18");
    let list = rpc(&mut p, json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}));
    assert!(list["result"]["tools"].as_array().expect("tools").len() >= 10);
    let call = rpc(&mut p, json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "cv_update_profile", "arguments": {"summary": "Ny profil."}}}));
    assert_eq!(call["result"]["isError"], false);
    assert_eq!(p.candidate.summary, "Ny profil.");
    let bad = rpc(&mut p, json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {"name": "rm_rf"}}));
    assert_eq!(bad["error"]["code"], -32602);
    assert_eq!(serde_json::from_str::<Value>(&handle(&mut p, "{oops").expect("reply")).expect("json")["error"]["code"], -32700);
}

#[test]
fn broken_requests_get_an_answer_and_tools_say_what_they_do() {
    let mut p = Project::example();
    // A batch or a request without a method must be answered, or the client waits forever.
    assert_eq!(rpc(&mut p, json!([{"jsonrpc": "2.0", "id": 1, "method": "ping"}]))["error"]["code"], -32600);
    assert_eq!(rpc(&mut p, json!({"jsonrpc": "2.0", "id": 2}))["error"]["code"], -32600);
    // A reply to something we never sent is not answered.
    assert!(handle(&mut p, &json!({"jsonrpc": "2.0", "id": 3, "result": {}}).to_string()).is_none());
    let list = rpc(&mut p, json!({"jsonrpc": "2.0", "id": 4, "method": "tools/list"}));
    let tool = |name: &str| list["result"]["tools"].as_array().expect("tools").iter().find(|t| t["name"] == name).cloned().expect(name);
    assert_eq!(tool("cv_read")["annotations"]["readOnlyHint"], true);
    assert_eq!(tool("cv_job_save")["annotations"]["readOnlyHint"], false);
    assert_eq!(tool("cv_job_remove")["annotations"]["destructiveHint"], true);
    // JSON answers come as structured content too.
    let check = rpc(&mut p, json!({"jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": {"name": "cv_check", "arguments": {}}}));
    assert!(check["result"]["structuredContent"]["pages"].as_u64().is_some());
    let done = rpc(&mut p, json!({"jsonrpc": "2.0", "id": 6, "method": "tools/call", "params": {"name": "cv_update_profile", "arguments": {"summary": "X."}}}));
    assert!(done["result"].get("structuredContent").is_none());
}

#[test]
fn every_built_in_language_by_code_or_name() {
    let mut p = Project::example();
    let list: Value = serde_json::from_str(&cv_mcp::call(&mut p, "cv_list_languages", &json!({})).text).expect("json");
    let list = list.as_array().expect("list");
    assert!(list.len() >= 80, "{}", list.len());
    for l in list {
        let code = l["code"].as_str().expect("code");
        let out = cv_mcp::call(&mut p, "cv_set_language", &json!({"language": code}));
        assert!(!out.is_error, "{code}: {}", out.text);
        let read: Value = serde_json::from_str(&cv_mcp::call(&mut p, "cv_read", &json!({})).text).expect("json");
        assert_eq!(read["cv_language"], l["name"], "{code}");
    }
    assert!(!cv_mcp::call(&mut p, "cv_set_language", &json!({"language": "deutsch"})).is_error);
    assert_eq!(p.options.headings.as_ref().expect("headings").language, "Deutsch");
    assert!(p.options.headings.as_ref().expect("headings").is_complete(), "built-in headings, not empty ones");
    // Back to Norwegian clears the German headings.
    cv_mcp::call(&mut p, "cv_set_language", &json!({"language": "no"}));
    assert!(p.options.headings.is_none() && !p.is_english());
    assert!(cv_mcp::call(&mut p, "cv_set_language", &json!({"language": "Klingon"})).is_error);
    // cv_set_headings takes a code too.
    cv_mcp::call(&mut p, "cv_set_headings", &json!({"language": "pt-BR"}));
    assert!(p.options.headings.as_ref().expect("headings").is_complete());
}

#[test]
fn read_leaves_out_the_portrait_and_approval() {
    let mut p = Project::example();
    p.candidate.photo = "data:image/jpeg;base64,AAAA".into();
    let out = cv_mcp::call(&mut p, "cv_read", &json!({}));
    assert!(!out.text.contains("base64"));
    assert!(!out.text.contains("facts_confirmed"));
    assert!(out.text.contains(&p.experience[0].id));
}

#[test]
fn jobs_are_added_changed_and_removed_with_checked_dates() {
    let mut p = Project::default();
    let added = cv_mcp::call(&mut p, "cv_job_save", &json!({"title": "Ingeniør", "company": "Firma AS", "start": "2021-09", "end": "now", "bullets": ["Leverte X", " "]}));
    assert!(!added.is_error, "{}", added.text);
    assert_eq!(p.experience.len(), 1);
    let j = &p.experience[0];
    assert_eq!((j.start.as_str(), j.end.clone(), j.bullets.clone()), ("2021-09", None, vec!["Leverte X".to_string()]));
    let id = j.id.clone();
    let bad = cv_mcp::call(&mut p, "cv_job_save", &json!({"id": id, "start": "last spring"}));
    assert!(bad.is_error);
    assert_eq!(p.experience[0].start, "2021-09", "a bad date changes nothing");
    let changed = cv_mcp::call(&mut p, "cv_job_save", &json!({"id": id, "end": "2024-03"}));
    assert_eq!(p.experience[0].end.as_deref(), Some("2024-03"));
    assert!(changed.change.expect("change").contains("sluttdatoen"));
    assert!(cv_mcp::call(&mut p, "cv_job_save", &json!({"id": "nope"})).is_error);
    assert!(cv_mcp::call(&mut p, "cv_job_remove", &json!({"id": id})).change.is_some());
    assert!(p.experience.is_empty());
}

#[test]
fn lists_layout_language_and_checks() {
    let mut p = Project::example();
    cv_mcp::call(&mut p, "cv_skills_set", &json!({"skills": [{"group": "Automasjon", "name": "PLS"}, {"name": ""}]}));
    assert_eq!(p.skills.len(), 1);
    cv_mcp::call(&mut p, "cv_interests_set", &json!({"interests": [{"label": "a"}, {"label": "b"}, {"label": "c"}, {"label": "d"}]}));
    assert_eq!(p.options.interest_ids.len(), 3, "at most three are shown");
    assert!(cv_mcp::call(&mut p, "cv_education_set", &json!({"education": [{"qualification": "Bachelor", "start": "2010", "end": "someday"}]})).is_error);
    assert!(cv_mcp::call(&mut p, "cv_set_layout", &json!({"layout": "compact"})).change.is_some());
    assert_eq!(p.options.layout, "compact");
    assert!(cv_mcp::call(&mut p, "cv_set_layout", &json!({"layout": "fancy"})).is_error);
    cv_mcp::call(&mut p, "cv_set_language", &json!({"language": "en"}));
    assert!(p.is_english());
    let check: Value = serde_json::from_str(&cv_mcp::call(&mut p, "cv_check", &json!({})).text).expect("json");
    assert!(check["pages"].as_u64().expect("pages") >= 1);
    assert!(check["blocks_export"].as_array().expect("list").iter().all(|b| !b.as_str().unwrap_or("").starts_with("approvals:")));
}

#[test]
fn designs_contact_line_order_and_own_sections() {
    let mut p = Project::example();
    let list: Value = serde_json::from_str(&cv_mcp::call(&mut p, "cv_list_designs", &json!({})).text).expect("json");
    assert!(list.as_array().expect("list").iter().any(|d| d["id"] == "rr-onyx"));
    assert!(cv_mcp::call(&mut p, "cv_set_layout", &json!({"layout": "rcv-harvard"})).change.is_some());
    assert_eq!(p.options.layout, "rcv-harvard");

    let out = cv_mcp::call(&mut p, "cv_contact_set", &json!({"extra": [{"label": "GitHub", "value": "github.com/ingrid"}, {"value": ""}], "order": ["linkedin", "contact_ai_1", "email"]}));
    assert!(!out.is_error, "{}", out.text);
    assert_eq!(p.candidate.extra.len(), 1, "empty lines are dropped");
    let parts = cv_core::text::contact_parts(&p);
    assert!(parts[0].starts_with("linkedin.com") && parts[1] == "GitHub: github.com/ingrid", "{parts:?}");

    let added = cv_mcp::call(&mut p, "cv_custom_section_save", &json!({"title": "Prosjekter", "items": [{"title": "Ny barnehage", "date": "2023", "bullets": ["Koordinerte 12 underleverandører."]}]}));
    assert!(added.text.contains("section_ai_1"));
    assert!(cv_mcp::call(&mut p, "cv_section_order", &json!({"order": ["profile", "section_ai_1", "nonsense"]})).is_error);
    assert!(!cv_mcp::call(&mut p, "cv_section_order", &json!({"order": ["section_ai_1", "profile"]})).is_error);
    assert_eq!(cv_core::text::section_order(&p)[0], "section_ai_1");
    assert!(cv_mcp::call(&mut p, "cv_custom_section_remove", &json!({"id": "section_ai_1"})).change.is_some());
    assert!(p.custom_sections.is_empty() && !p.options.section_order.contains(&"section_ai_1".to_string()));
}

#[test]
fn colours_through_mcp() {
    let mut p = Project::example();
    let out = cv_mcp::call(&mut p, "cv_set_colors", &json!({"palette": {"accent": "#2e5e3e", "header_fill": "none", "ink": "blue"}, "section_colors": {"experience": "#7A2638"}}));
    assert!(out.change.is_some() && out.text.contains("ink"), "{}", out.text);
    assert_eq!(p.options.palette.accent.as_deref(), Some("#2E5E3E"));
    assert_eq!(p.options.palette.header_fill.as_deref(), Some("none"));
    assert!(p.options.palette.ink.is_none(), "a bad colour is ignored");
    assert_eq!(p.options.section_colors.get("experience").map(String::as_str), Some("#7A2638"));
    let faint = cv_mcp::call(&mut p, "cv_set_colors", &json!({"palette": {"ink": "#EEEEEE"}}));
    assert!(faint.text.contains("Readability"), "{}", faint.text);
    cv_mcp::call(&mut p, "cv_set_colors", &json!({"reset": true}));
    assert!(p.options.palette.is_empty() && p.options.section_colors.is_empty());
}

#[test]
fn page_setup_through_mcp_adds_pages_and_columns() {
    let mut p = Project::example();
    let out = cv_mcp::call(&mut p, "cv_page_setup", &json!({"margins": "narrow", "columns": "left", "page_breaks": ["education", "nonsense"], "page_breaks_after": ["profile"]}));
    assert!(out.text.contains("3 page(s)") && out.text.contains("advise 2") && out.text.contains("nonsense"), "{}", out.text);
    assert_eq!(p.options.page.page_breaks, vec!["education".to_string()]);
    assert_eq!(p.options.page.page_breaks_after, vec!["profile".to_string()]);
    assert!(cv_core::layouts::effective(&p).columns.is_some());
    cv_mcp::call(&mut p, "cv_page_setup", &json!({"reset": true}));
    assert!(p.options.page.is_default());
}

#[test]
fn headings_in_any_language() {
    let mut p = Project::example();
    assert!(cv_mcp::call(&mut p, "cv_set_headings", &json!({"language": "Deutsch"})).change.is_some());
    let plain = cv_core::checks::plain_text(&p);
    assert!(plain.contains("BERUFSERFAHRUNG") && plain.contains("heute"), "{plain}");
    let out = cv_mcp::call(&mut p, "cv_set_headings", &json!({"language": "Kiswahili", "experience": "Uzoefu wa kazi"}));
    assert!(out.text.contains("missing"), "{}", out.text);
    assert!(cv_core::checks::plain_text(&p).contains("UZOEFU WA KAZI"));
    assert!(cv_core::checks::plain_text(&p).contains("EDUCATION"), "missing ones fall back to English");
    cv_mcp::call(&mut p, "cv_set_headings", &json!({"language": "Norsk"}));
    assert!(p.options.headings.is_none() && !p.is_english());
    assert!(cv_core::checks::plain_text(&p).contains("ARBEIDSERFARING"));
}

/// The words of the CV's plain text, as the PDF, Word and text downloads print it.
fn printed(p: &Project) -> String {
    cv_core::checks::plain_text(p)
}

#[test]
fn an_edited_bullet_never_takes_a_hidden_bullets_place() {
    let mut p = Project::example();
    let job = p.experience[0].clone();
    let hidden = job.bullet_ids[1].clone();
    assert!(!cv_mcp::call(&mut p, "cv_set_visible", &json!({"ids": [hidden], "visible": false})).is_error);
    // The AI drops the hidden bullet and shortens the third one.
    let edited = format!("{} (kortere)", job.bullets[2]);
    let out = cv_mcp::call(&mut p, "cv_job_save", &json!({"id": job.id, "bullets": [job.bullets[0], edited]}));
    assert!(!out.is_error, "{}", out.text);
    let j = &p.experience[0];
    assert_eq!(j.bullets, vec![job.bullets[0].clone(), edited.clone()]);
    assert_eq!(j.bullet_ids[0], job.bullet_ids[0], "the unchanged bullet keeps its id");
    assert_eq!(j.bullet_ids[1], job.bullet_ids[2], "the edited bullet keeps its own id");
    assert!(!p.is_hidden(&j.bullet_ids[1]), "the edited bullet is shown");
    assert!(printed(&p).contains(&edited), "the edited bullet is in the CV:\n{}", printed(&p));
    // The hidden bullet is gone, and the model is told so.
    assert!(p.options.hidden.is_empty());
    assert!(out.text.contains("hidden item(s) no longer exist") && out.text.contains(&job.bullets[1]), "{}", out.text);
}

#[test]
fn a_whole_new_set_of_bullets_does_not_inherit_a_hidden_id() {
    let mut p = Project::example();
    let job = p.experience[0].clone();
    p.set_hidden(&job.bullet_ids[1], true);
    // Two unrelated new lines for three old ones: none of them is an edit of the hidden one.
    let out = cv_mcp::call(&mut p, "cv_job_save", &json!({"id": job.id, "bullets": ["Ledet prosjekt A", "Ledet prosjekt B"]}));
    assert!(!out.is_error, "{}", out.text);
    assert!(p.experience[0].bullet_ids.iter().all(|id| !p.is_hidden(id) && !job.bullet_ids.contains(id)));
    assert!(printed(&p).contains("Ledet prosjekt A") && printed(&p).contains("Ledet prosjekt B"));
}

#[test]
fn a_renamed_hidden_skill_stays_hidden() {
    let mut p = Project::example();
    let skill = p.skills[0].clone();
    assert_eq!(skill.name, "fremdriftsplaner");
    p.set_hidden(&skill.id, true);
    let mut skills: Vec<Value> = p.skills.iter().map(|s| json!({"group": s.group, "name": s.name})).collect();
    skills[0] = json!({"group": skill.group, "name": "fremdriftsplaner (avansert)"});
    skills.push(json!({"group": "Verktøy", "name": "AutoCAD"}));
    let out = cv_mcp::call(&mut p, "cv_skills_set", &json!({"skills": skills}));
    assert!(!out.is_error, "{}", out.text);
    let renamed = p.skills.iter().find(|s| s.name == "fremdriftsplaner (avansert)").expect("renamed");
    assert_eq!(renamed.id, skill.id, "the renamed skill keeps its id");
    assert!(p.is_hidden(&renamed.id), "and stays hidden");
    assert!(!printed(&p).contains("fremdriftsplaner (avansert)"), "{}", printed(&p));
    assert!(printed(&p).contains("AutoCAD"));
    assert!(out.text.contains("still hidden") && out.text.contains("fremdriftsplaner (avansert)"), "{}", out.text);
}

#[test]
fn a_hidden_skill_replaced_by_something_else_is_reported() {
    let mut p = Project::example();
    let skill = p.skills[0].clone();
    p.set_hidden(&skill.id, true);
    let mut skills: Vec<Value> = p.skills.iter().skip(1).map(|s| json!({"group": s.group, "name": s.name})).collect();
    skills.push(json!({"name": "Revit"}));
    skills.push(json!({"name": "AutoCAD"}));
    let out = cv_mcp::call(&mut p, "cv_skills_set", &json!({"skills": skills}));
    assert!(!out.is_error, "{}", out.text);
    assert!(p.options.hidden.is_empty(), "nothing new is hidden: {:?}", p.options.hidden);
    assert!(printed(&p).contains("Revit") && printed(&p).contains("AutoCAD"));
    assert!(out.text.contains("1 hidden item(s) no longer exist") && out.text.contains("skill «Prosjekt · fremdriftsplaner»"), "{}", out.text);
}

#[test]
fn read_marks_what_is_hidden_and_the_rules_say_what_hiding_means() {
    let mut p = Project::example();
    let skill = p.skills[1].id.clone();
    let bullet = (p.experience[0].bullet_ids[2].clone(), p.experience[0].bullets[2].clone());
    p.set_hidden(&skill, true);
    p.set_hidden(&bullet.0, true);
    let read: Value = serde_json::from_str(&cv_mcp::call(&mut p, "cv_read", &json!({})).text).expect("json");
    assert_eq!(read["skills"][1]["hidden"], json!(true));
    assert!(read["skills"][0].get("hidden").is_none(), "a shown skill has no mark");
    assert_eq!(read["experience"][0]["hidden_bullets"], json!([bullet.1]));
    assert!(read["experience"][1].get("hidden_bullets").is_none());
    assert!(tools::INSTRUCTIONS.contains("\"hidden\": true") && tools::INSTRUCTIONS.contains("hidden_bullets"));
}

#[test]
fn a_hidden_bullet_deleted_one_edited_and_one_added_keeps_the_edited_one_shown() {
    let mut p = Project::example();
    let job = p.experience[0].clone();
    p.set_hidden(&job.bullet_ids[1], true);
    let edited = format!("{} (kortere)", job.bullets[2]);
    // As many lines changed as were replaced, but the edited one is plainly the third.
    let out = cv_mcp::call(&mut p, "cv_job_save", &json!({"id": job.id, "bullets": [job.bullets[0], edited, "Ledet et nytt prosjekt"]}));
    assert!(!out.is_error, "{}", out.text);
    let j = &p.experience[0];
    assert_eq!(j.bullet_ids[1], job.bullet_ids[2], "the edited bullet keeps its own id");
    assert!(printed(&p).contains(&edited), "the edited bullet is in the CV");
    // The new line is shown, not hidden: the deleted hidden line is gone, and the model hears about it.
    assert!(!p.is_hidden(&j.bullet_ids[2]), "a new line is never hidden");
    assert!(p.options.hidden.is_empty(), "{:?}", p.options.hidden);
    assert!(printed(&p).contains("Ledet et nytt prosjekt"));
    assert!(out.text.contains("1 hidden item(s) no longer exist"), "{}", out.text);
}

#[test]
fn removing_a_job_with_hidden_bullets_needs_no_note() {
    let mut p = Project::example();
    let job = p.experience[0].clone();
    p.set_hidden(&job.bullet_ids[0], true);
    let out = cv_mcp::call(&mut p, "cv_job_remove", &json!({"id": job.id}));
    assert!(!out.is_error && !out.text.contains("Note:"), "{}", out.text);
    // Nor a plain edit of something else.
    let mut p = Project::example();
    p.set_hidden(&p.skills[0].id.clone(), true);
    let out = cv_mcp::call(&mut p, "cv_update_profile", &json!({"headline": "Prosjektleder"}));
    assert!(!out.text.contains("Note:"), "{}", out.text);
}
