//! What My work, Backlog, Pipelines and Log say without anything to list.

use cruisectl::domain::Snapshot;
use cruisectl::ports::{Ask, GitHubAsk, Ports, not_connected};
use cruisectl::protocol::ToUi;

use super::lists::*;
use super::support::*;

/// What the engine has before anything is connected.
fn unconnected() -> Snapshot {
    let Ports { jira, github, .. } = not_connected();
    let problems = [
        wait(jira.fetch(&Ask::everything()))
            .expect_err("no Jira")
            .to_string(),
        wait(github.fetch(&GitHubAsk::default()))
            .expect_err("no GitHub")
            .to_string(),
    ];
    Snapshot {
        demo: false,
        synced_at: None,
        columns: Vec::new(),
        problems: problems.to_vec(),
        ..without_data(snapshot())
    }
}

#[test]
fn every_empty_screen_says_why() {
    let cases = [
        (
            ":work",
            "No active sprint. Start one with :sprint start, or open :backlog.",
        ),
        (":backlog", "No stories yet. Write the first one with :new."),
        (
            ":pipelines",
            "No pipeline runs yet. Runs of GitHub Actions show up here.",
        ),
        (
            ":log",
            "Nothing here yet. What you do in cruisectl shows up here.",
        ),
    ];
    for (command, text) in cases {
        let ui = open(command, without_data(snapshot()));
        assert_shows(&ui, &[text]);
        assert_eq!(cursor_row(&ui), "", "{command}");
    }
}

#[test]
fn without_a_connection_the_screens_point_to_the_demo() {
    let jira = "No connection to Jira yet. Try: cruisectl --demo";
    let github = "No connection to GitHub yet. Try: cruisectl --demo";
    for (command, text) in [
        (":work", jira),
        (":board", jira),
        (":backlog", jira),
        (":pipelines", github),
    ] {
        assert_shows(&open(command, unconnected()), &[text]);
    }
}

#[test]
fn unread_runs_are_not_called_none() {
    let mut data = without_data(snapshot());
    let mut repo = snapshot().repos.first().expect("a repo").clone();
    repo.synced_at = None;
    data.repos = vec![repo];

    let unread = "The pipeline runs were not read yet.";
    let ui = open(":pipelines", data.clone());
    assert_shows(&ui, &[unread]);
    assert!(!ui.shows("No pipeline runs"), "{}", ui.text());

    // The pull requests can be there without the runs.
    data.problems = vec!["GitHub: shop/pay: The pipeline runs couldn't be read.".into()];
    let ui = open(":pipelines", data);
    assert_shows(&ui, &[unread]);
    assert!(!ui.shows("No pipeline runs"), "{}", ui.text());
    assert!(!ui.shows("No data from GitHub"), "{}", ui.text());
}

#[test]
fn data_from_before_stays_visible_without_a_connection() {
    let data = Snapshot {
        problems: unconnected().problems,
        ..snapshot()
    };
    for command in [":work", ":backlog", ":pipelines"] {
        let ui = open(command, data.clone());
        assert!(!ui.shows("--demo"), "{command}");
    }
}

/// The engine has started, and nothing has answered yet.
pub fn never_synced() -> Snapshot {
    Snapshot {
        synced_at: None,
        repos: Vec::new(),
        github_me: None,
        ..without_data(snapshot())
    }
}

#[test]
fn before_the_first_answer_the_screens_are_loading() {
    for command in [":work", ":board", ":backlog", ":pipelines"] {
        let ui = open(command, never_synced());
        assert_shows(&ui, &["Loading..."]);
        for wrong in [
            "No connection",
            "No active sprint.",
            "No stories",
            "No pipeline",
        ] {
            assert!(!ui.shows(wrong), "{command}\n{}", ui.text());
        }
    }
    let log = open(":log", never_synced());
    assert!(!log.shows("Loading"), "the log needs no answer");
}

#[test]
fn a_source_that_fails_from_the_start_is_not_called_loading() {
    let data = Snapshot {
        problems: vec!["Jira didn't answer in time.".into()],
        ..never_synced()
    };
    for command in [":work", ":board", ":backlog"] {
        assert_shows(&open(command, data.clone()), &["No data from Jira yet."]);
    }
}

#[test]
fn my_work_does_not_promise_anything_before_jira_answered() {
    let data = Snapshot {
        sessions: snapshot().sessions,
        ..never_synced()
    };

    let ui = open(":work", data);

    assert_shows(&ui, &["PAY-151", "Waiting for others  0", "Loading..."]);
    assert!(!ui.shows("Nothing left to do."), "{}", ui.text());
}

/// The agents can answer before Jira does, so their stories are named already.
fn only_agents() -> Snapshot {
    Snapshot {
        sessions: snapshot().sessions,
        ..never_synced()
    }
}

/// The screens that name the story of an agent, and the keys that open it.
const TO_STORIES: [(&str, &str); 2] = [(":work", "\r"), (":agents", "gs")];
const STOPPED: &str = " The engine isn't running. Press r to restart it.";

fn open_story(ui: &mut Ui, keys: &str) {
    match keys {
        "\r" => ui.key(ENTER),
        keys => ui.keys(keys),
    };
}

#[test]
fn a_story_that_has_not_come_yet_is_not_called_gone() {
    for (command, keys) in TO_STORIES {
        let mut ui = open(command, only_agents());
        ui.keys("/PAY-151");
        ui.key(ENTER);

        open_story(&mut ui, keys);
        let text = " PAY-151 isn't loaded yet. Try again in a moment.";
        assert_eq!(ui.bottom(), text, "{command}");

        ui.app.on_message(ToUi::Snapshot(Box::new(snapshot())));
        open_story(&mut ui, keys);
        assert!(ui.shows("1 Overview"), "{command}\n{}", ui.text());
    }
}

#[test]
fn a_story_that_can_not_come_says_what_is_wrong_with_jira() {
    let cases = [
        (
            unconnected().problems,
            " No connection to Jira yet. Try: cruisectl --demo",
        ),
        (
            vec!["Jira didn't answer in time.".into()],
            " PAY-151 isn't loaded yet. There is no data from Jira so far.",
        ),
    ];
    for (problems, text) in cases {
        for (command, keys) in TO_STORIES {
            let data = Snapshot {
                problems: problems.clone(),
                ..only_agents()
            };
            let mut ui = open(command, data);
            ui.keys("/PAY-151");
            ui.key(ENTER);

            open_story(&mut ui, keys);

            assert_eq!(ui.bottom(), text, "{command}");
        }
    }
}

/// Nothing more comes without it, however long the user waits.
#[test]
fn without_the_engine_nobody_is_told_to_wait_for_a_story() {
    for (command, keys) in TO_STORIES {
        let mut ui = open(command, only_agents());
        ui.keys("/PAY-151");
        ui.key(ENTER);
        ui.app.on_message(ToUi::Bye);

        open_story(&mut ui, keys);

        assert_eq!(ui.bottom(), STOPPED, "{command}");
    }
}

/// The engine would say that it can't find the story.
#[test]
fn no_agent_is_asked_for_a_story_that_has_not_come_yet() {
    let mut ui = open(":work", only_agents());
    ui.keys("/PAY-151");
    ui.key(ENTER);

    assert_eq!(ui.keys("s"), []);
    let text = " PAY-151 isn't loaded yet. Try again in a moment.";
    assert_eq!(ui.bottom(), text);

    // The engine knows what to say of one that is there, and of one that is gone.
    let here = Snapshot {
        synced_at: None,
        ..snapshot()
    };
    let gone = Snapshot {
        synced_at: snapshot().synced_at,
        ..only_agents()
    };
    for data in [here, gone] {
        let mut ui = open(":work", data);
        ui.keys("/PAY-151");
        ui.key(ENTER);
        assert_eq!(ui.keys("s").len(), 1);
    }
}

#[test]
fn a_missing_connection_is_named_once() {
    let times = |ui: &Ui| ui.text().matches("No connection to").count();
    for command in [":work", ":board", ":backlog", ":pipelines", ":log"] {
        let ui = open(command, unconnected());
        assert_eq!(times(&ui), 1, "{command}\n{}", ui.text());
    }
    // Where something else is on the screen, the message line says it.
    for keys in ["/zzz", "?"] {
        let mut ui = open(":work", unconnected());
        ui.keys(keys);
        if keys != "?" {
            ui.key(ENTER);
        }
        assert_eq!(times(&ui), 1, "{keys}\n{}", ui.text());
    }
    let mut data = unconnected();
    data.problems.push("The disk is full.".into());
    let ui = open(":work", data);
    assert_eq!(ui.bottom(), " The disk is full.");
}
