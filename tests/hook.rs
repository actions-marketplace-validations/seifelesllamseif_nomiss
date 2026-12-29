mod common;

use common::tree;
use nomiss::activity::{self, Did, State};
use nomiss::check::done_when;
use nomiss::helpers::clock::{ms, now_ms};
use nomiss::log;
use nomiss::store::Blueprint;
use serde_json::json;
use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::{Duration, UNIX_EPOCH};

fn nomiss(dir: &std::path::Path, home: &std::path::Path, args: &[&str], stdin: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_nomiss")).args(args).current_dir(dir).env("HOME", home)
        .env_remove("NOMISS_FROM_THE_MAP") // set for an agent the map started, which may run these tests: the hook is silent there
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    // An agent that is not done yet is told so with a 1, and nothing on stderr.
    assert!(out.status.success() || out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn init_adds_the_stop_hook_for_the_hosts_in_use_and_keeps_their_config() {
    let home = tree(&[(".claude/x", ""), (".cursor/x", "")]);
    let dir = tree(&[
        (".claude/settings.json", "{\n  \"permissions\": { \"allow\": [\"Bash(ls)\"] },\n  \"hooks\": { \"PreToolUse\": [] }\n}\n"),
        (".gemini/settings.json", "{ // comments: not plain JSON\n}\n"),
    ]);
    nomiss(&dir, &home, &["init", "--agents"], "");
    let claude = fs::read_to_string(dir.join(".claude/settings.json")).unwrap();
    assert!(claude.find("permissions").unwrap() < claude.find("PreToolUse").unwrap() && claude.find("PreToolUse").unwrap() < claude.find("\"Stop\"").unwrap(), "{claude}");
    assert!(claude.contains("nomiss hook stop claude"));
    let cursor: serde_json::Value = serde_json::from_str(&fs::read_to_string(dir.join(".cursor/hooks.json")).unwrap()).unwrap();
    assert_eq!(cursor["version"], 1);
    assert_eq!(cursor["hooks"]["stop"][0]["loop_limit"], 1);
    assert!(!dir.join(".codex").exists(), "codex is not used here");
    assert_eq!(fs::read_to_string(dir.join(".gemini/settings.json")).unwrap(), "{ // comments: not plain JSON\n}\n");
    nomiss(&dir, &home, &["init", "--agents"], "");
    assert_eq!(fs::read_to_string(dir.join(".claude/settings.json")).unwrap(), claude, "twice changes nothing");
}

/// Output that is not a terminal is an agent's or a script's: it is told to ask, once, and nothing is added.
#[test]
fn a_new_map_has_the_agent_ask_about_the_hook_and_an_old_one_does_not() {
    let home = tree(&[(".claude/x", ""), (".gemini/x", "")]);
    let dir = tree(&[]);
    let said = nomiss(&dir, &home, &["init"], "");
    assert!(said.contains("ask the user once") && said.contains("nomiss init --agents=claude (with") && said.contains("not tried yet: gemini"), "{said}");
    assert!(!dir.join(".claude").exists() && !dir.join(".gemini").exists());
    assert!(!nomiss(&dir, &home, &["init"], "").contains("ask the user once"));
    let said = nomiss(&dir, &home, &["init", "--agents=codex"], "");
    assert!(dir.join(".codex/hooks.json").exists() && !dir.join(".claude").exists() && said.contains("once you trust this project"), "only the one named: {said}");
    assert!(!nomiss(&tree(&[]), &tree(&[]), &["init"], "").contains("ask the user once"), "no agent here, nothing to ask");
    let nowhere = tree(&[]);
    let refused = Command::new(env!("CARGO_BIN_EXE_nomiss")).args(["init", "--agents=clippy"]).arg(&nowhere).env("HOME", &home).output().unwrap();
    assert!(!refused.status.success() && !nowhere.join("map").exists(), "a name it does not know changes nothing");
}

#[test]
fn the_stop_hook_asks_once_for_what_this_session_left_behind() {
    let home = tree(&[]);
    let dir = tree(&[
        ("map/MAP.md", "---\nstage: 7\nreview: all\n---\n"),
        ("map/07-foundations/tooling.md", "---\nstatus: done\nby: a\n---\n## Decision\nx\n## Evidence\n- package.json\n"),
        ("map/07-foundations/repository.md", "---\nstatus: done\n---\n## Decision\nold backlog\n## Evidence\n- README.md\n"),
        ("package.json", "{}"),
        ("README.md", "x"),
    ]);
    let git = |args: &[&str]| assert!(Command::new("git").arg("-C").arg(&dir).args(["-c", "user.name=t", "-c", "user.email=t@t"]).args(args).status().unwrap().success());
    git(&["init", "-q", "-b", "main"]);
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "before the session"]);
    std::thread::sleep(std::time::Duration::from_millis(1100)); // git dates are whole seconds
    let transcript = dir.join(".git/transcript.jsonl");
    fs::write(&transcript, "").unwrap();
    let event = |extra: &str| format!("{{\"cwd\":{:?},\"transcript_path\":{:?}{extra}}}", dir.display().to_string(), transcript.display().to_string());
    let stop = |host: &str, extra: &str| serde_json::from_str::<serde_json::Value>(&nomiss(&dir, &home, &["hook", "stop", host], &event(extra))).unwrap();

    assert_eq!(stop("claude", ""), json!({}), "nothing done this session, the old backlog is check's");
    fs::write(dir.join("package.json"), "{\"scripts\":{}}").unwrap();
    // Told by `working --done`, the agent is asked again only about a decision its change may have made wrong.
    fs::write(dir.join("map/07-foundations/branching.md"), "---\nstatus: done\nkey: true\nby: a\n---\n## Decision\nz\n").unwrap();
    nomiss(&dir, &home, &["working", "--done", "--as", "a"], "");
    let reason = stop("codex", "")["reason"].as_str().unwrap().to_string();
    assert!(reason.contains("07-foundations/tooling: x") && !reason.contains("second look") && !reason.contains("branching"), "{reason}");
    fs::remove_file(dir.join("map/07-foundations/branching.md")).unwrap();
    git(&["commit", "-q", "-am", "a script"]);
    let claude = stop("claude", "");
    assert_eq!(claude["decision"], "block");
    let reason = claude["reason"].as_str().unwrap();
    assert!(reason.contains("Update the Decision of any it makes wrong") && reason.contains("07-foundations/tooling: x") && !reason.contains("repository"), "{reason}");
    assert_eq!(stop("codex", "")["decision"], "block");
    assert_eq!(stop("gemini", "")["decision"], "block");
    assert!(stop("cursor", ",\"status\":\"completed\",\"loop_count\":0")["followup_message"].as_str().unwrap().contains("tooling"));
    // Asked once: a continued turn, a Cursor follow-up or an aborted run may end.
    assert_eq!(stop("claude", ",\"stop_hook_active\":true"), json!({}));
    assert_eq!(stop("cursor", ",\"status\":\"completed\",\"loop_count\":1"), json!({}));
    assert_eq!(stop("cursor", ",\"status\":\"aborted\",\"loop_count\":0"), json!({}));

    // The step updated and committed: its second look can wait for others, unless skipping the step hurts somebody.
    let holds: String = done_when(&Blueprint::installed().steps["07-foundations/tooling"]).iter().map(|line| format!("- Holds: {} Checked: package.json\n", &line[2..])).collect();
    let step = format!("---\nstatus: done\nby: a\n---\n## Decision\ny\n## Evidence\n- package.json\n{holds}");
    fs::write(dir.join("map/07-foundations/tooling.md"), &step).unwrap();
    git(&["commit", "-q", "-am", "the step"]);
    assert_eq!(stop("claude", ""), json!({}));
    fs::write(dir.join("map/07-foundations/tooling.md"), step.replace("by: a", "by: a\nkey: true")).unwrap();
    git(&["commit", "-q", "-am", "a key step"]);
    let reason = stop("claude", "")["reason"].as_str().unwrap().to_string();
    assert!(reason.contains("wait for a second look") && reason.contains("run `nomiss review`") && !reason.contains("commit?") && !reason.contains("Update the Decision"), "{reason}");
}

/// A session does one piece of work after another. A skill counts once for each, and for the next one after the last ended.
#[test]
fn the_stop_hook_puts_a_skill_on_record_once_for_each_work_it_was_opened_for() {
    let home = tree(&[]);
    let dir = tree(&[("map/MAP.md", "---\nstage: 8\n---\n")]);
    let at = |time: &str| format!("2026-01-02T{time}:00.000Z");
    // As its host writes a session down, an event a line. A line that repeats an earlier call carries no time.
    let line = |time: &str, part: serde_json::Value| format!("{}\n", json!({ "timestamp": (!time.is_empty()).then(|| at(time)), "message": { "content": [part] } }));
    let call = |(skill, time): (&str, &str)| line(time, json!({ "type": "tool_use", "name": "Skill", "input": { "skill": skill } }));
    let transcript = dir.join("session.jsonl");
    // One command ends the second piece and then reads a skill: it is made before that end, its host notes that it
    // started, and it comes back after that end. The next call is made at that end and never comes back, and opens a
    // skill that is opened once more later.
    let ends_and_reads = [
        line("11:29", json!({ "type": "tool_use", "id": "toolu_3", "name": "Bash", "input": { "command": "nomiss working --done --as claude && cat .claude/skills/three/SKILL.md" } })),
        format!("{}\n", json!({ "timestamp": at("11:29"), "type": "call-started", "toolUseId": "toolu_3" })),
        line("11:30", json!({ "type": "tool_use", "id": "toolu_4", "name": "Skill", "input": { "skill": "four" } })),
        line("11:31", json!({ "type": "tool_result", "tool_use_id": "toolu_3" })),
    ].concat();
    fs::write(&transcript, [("one", "09:50"), ("one", "10:05"), ("two", "10:12"), ("two", "10:14"), ("two", "10:25"), ("two", "11:05"), ("three", "11:10")].map(call).concat() + &ends_and_reads + &[("four", "11:32"), ("five", "")].map(call).concat()).unwrap();
    // The same agent in another checkout, whose reports are elsewhere, and somebody else.
    let said = |(agent, time, step): (&str, &str, &str)| json!({ "agent": agent, "step": step, "state": if step.is_empty() { "done" } else { "working" }, "at": ms(&at(time)) });
    let mut elsewhere = [("claude", "10:11", "07-foundations/tooling"), ("claude", "10:13", "")].map(said);
    elsewhere.iter_mut().for_each(|r| r["tree"] = "other".into());
    log::add(&dir, &elsewhere.map(|r| r.to_string())).unwrap();
    let stop = || nomiss(&dir, &home, &["hook", "stop", "claude"], &json!({ "cwd": dir, "transcript_path": transcript }).to_string());
    let used = || log::all(&dir).iter().rev().filter(|r| r["used"].is_string() && r["helped"].is_null()).map(|r| json!([r["used"], r["at"], r["step"]])).collect::<Vec<_>>();
    stop();
    assert!(used().is_empty(), "nothing says that it works in this checkout");
    // Two pieces of work, the first on three steps, two of them named at one moment. What a skill did can be said before the session shows that it was opened.
    let here = [("claude", "10:00", "08-implementation/frontend"), ("claude", "10:10", "08-implementation/api"), ("claude", "10:10", "08-implementation/backend"), ("helper", "10:11", "08-implementation/api"), ("claude", "10:20", ""), ("claude", "11:00", "09-quality/unit-testing"), ("claude", "11:30", "")].map(said);
    let judged = json!({ "agent": "claude", "step": "09-quality/unit-testing", "state": "working", "at": ms(&at("11:15")), "used": "three", "helped": true, "why": "less of it" });
    let reports = activity::file(&dir).unwrap();
    fs::write(&reports, [&here[..], &[judged]].concat().iter().map(|r| format!("{r}\n")).collect::<String>()).unwrap();
    stop();
    let first = fs::read_to_string(&reports).unwrap();
    let [frontend, backend, testing] = ["08-implementation/frontend", "08-implementation/backend", "09-quality/unit-testing"].map(Some);
    assert_eq!(used(), [("one", "09:50", frontend), ("two", "10:12", backend), ("two", "10:25", testing), ("three", "11:10", testing), ("four", "11:30", None), ("three", "11:31", None)].map(|(skill, time, step)| json!([skill, ms(&at(time)), step])));
    nomiss(&dir, &home, &["working", "a third piece", "--as", "claude"], "");
    stop();
    assert_eq!(fs::read_to_string(&reports).unwrap().lines().count(), first.lines().count() + 1, "a second look adds nothing");
    let done = nomiss(&dir, &home, &["working", "--done", "--as", "claude"], "");
    assert!(["three", "four"].iter().all(|skill| done.contains(&format!("nomiss use {skill} "))) && ["one", "two"].iter().all(|skill| !done.contains(&format!("nomiss use {skill} "))), "{done}");
}

#[test]
fn an_agent_says_what_a_skill_did_for_the_work_it_was_opened_for() {
    let home = tree(&[]);
    let dir = tree(&[("map/MAP.md", "---\nstage: 8\n---\n")]);
    let run = |args: &[&str]| nomiss(&dir, &home, &[args, &["--as", "claude"]].concat(), "");
    let opened = |agent: &str, skill: &str, at: u64| activity::report(&dir, agent, State::Used(skill, Did::Found { at, step: None })).unwrap();
    // Others fill the file, and it is shortened again and again while this work goes on.
    let others: String = (0..900).map(|at| format!("{}\n", json!({ "agent": "main", "step": "08-implementation/api", "state": "working", "at": at }))).collect();
    let shorten = || {
        fs::OpenOptions::new().append(true).open(activity::file(&dir).unwrap()).unwrap().write_all(others.as_bytes()).unwrap();
        activity::report(&dir, "main", State::On("08-implementation/api", "", &[])).unwrap();
    };
    run(&["working", "the first piece"]);
    for _ in 0..3 { opened("claude", "one", now_ms()); }
    for at in 5..9 { opened("helper", "one", at); }
    for step in ["08-implementation/api", "08-implementation/backend", "08-implementation/frontend"] {
        run(&["working", step]);
        shorten();
    }
    let left = fs::read_to_string(activity::file(&dir).unwrap()).unwrap();
    assert_eq!(["claude", "helper", "main"].map(|agent| left.lines().filter(|line| line.contains(agent)).count()), [3, 2, 3], "how it began, where it is now and the last of each skill: {left}");
    // One that named no step began with the first skill it opened.
    assert_eq!(activity::began(&dir, "helper"), Some(UNIX_EPOCH + Duration::from_millis(5)));
    let done = run(&["working", "--done"]);
    assert!(done.starts_with("claude is not done") && done.contains("nomiss use one "), "{done}");
    run(&["use", "one", "--helped", "less of it"]);
    let late = now_ms();
    // What its session shows only once that was done, it was asked about already.
    for _ in 0..2 {
        assert!(run(&["working", "--done"]).starts_with("claude is done"));
        opened("claude", "one", late);
    }
    // Opened for the next piece before that has a name, and one more for the last that shows only now.
    opened("claude", "three", now_ms());
    shorten();
    assert!(activity::current(&dir).iter().any(|r| r["agent"] == "claude" && r["state"] == "done" && r["step"] == "08-implementation/frontend"));
    assert_eq!(log::all(&dir).iter().filter(|r| r["state"] == "done").count(), 2, "the history has an end twice");
    run(&["working", "09-quality/unit-testing"]);
    shorten();
    for (skill, at) in [("two", late), ("four", now_ms())] { opened("claude", skill, at); }
    let done = run(&["working", "--done"]);
    assert!(["three", "four"].iter().all(|skill| done.contains(&format!("nomiss use {skill} "))) && ["one", "two"].iter().all(|skill| !done.contains(&format!("nomiss use {skill} "))), "{done}");
}

/// The checkouts of a repository share its history, and an agent of the same name does something else in each.
#[test]
fn each_checkout_has_its_own_work() {
    let (home, dir) = (tree(&[]), tree(&[("map/MAP.md", "---\nstage: 8\n---\n")]));
    let other = home.join("other");
    for args in [&["init", "-q"][..], &["add", "-A"], &["-c", "user.name=a", "-c", "user.email=a@a", "commit", "-qm", "first"], &["worktree", "add", "-q", other.to_str().unwrap()]] {
        assert!(Command::new("git").current_dir(&dir).args(args).output().unwrap().status.success(), "{args:?}");
    }
    let transcript = home.join("session.jsonl");
    for (dir, step) in [(&dir, "08-implementation/frontend"), (&other, "09-quality/unit-testing")] { nomiss(dir, &home, &["working", step, "--as", "claude"], ""); }
    // Any moment after both named their steps.
    fs::write(&transcript, format!("{}\n", json!({ "timestamp": "2096-03-01T00:00:00.000Z", "message": { "content": [{ "type": "tool_use", "name": "Skill", "input": { "skill": "one" } }] } }))).unwrap();
    for dir in [&other, &dir] { nomiss(dir, &home, &["hook", "stop", "claude"], &json!({ "cwd": dir, "transcript_path": transcript }).to_string()); }
    let used: Vec<_> = log::all(&dir).iter().filter(|r| r["used"].is_string()).map(|r| json!([r["step"], r["tree"]])).collect();
    // One moment for both: the one written later comes first.
    assert_eq!(used, [json!(["08-implementation/frontend", null]), json!(["09-quality/unit-testing", "other"])]);
}
