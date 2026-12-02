use serde::Deserialize;
use serde_env::{from_iter, from_iter_nested};
use std::collections::BTreeMap;

#[derive(Debug, Deserialize, PartialEq)]
#[serde(tag = "kind")]
enum Job {
    #[serde(rename = "Run_Shell", alias = "Execute_Shell")]
    Shell { command: String },
}

#[derive(Debug, Deserialize, PartialEq)]
#[serde(tag = "mode")]
enum Workflow {
    Batch { jobs: BTreeMap<String, Job> },
}

#[derive(Debug, Deserialize)]
struct DirectMap {
    #[serde(rename = "jobs")]
    _jobs: BTreeMap<String, Job>,
}

#[test]
fn maps_of_tagged_enums_work_inside_buffered_payloads() {
    let entries = [
        ("JOBS_BUILD_KIND", "Run_Shell"),
        ("JOBS_BUILD_COMMAND", "echo"),
    ];
    let err = from_iter_nested::<_, _, DirectMap>(entries).unwrap_err();
    assert!(
        err.to_string().contains("invalid type: string \"echo\""),
        "{err}"
    );

    let input = [("MODE", "Batch")].into_iter().chain(entries);
    assert_eq!(
        from_iter_nested::<_, _, Workflow>(input).unwrap(),
        Workflow::Batch {
            jobs: BTreeMap::from([(
                "build".into(),
                Job::Shell {
                    command: "echo".into()
                }
            )]),
        },
    );
}

#[derive(Debug, Deserialize)]
struct WrappedJob {
    #[serde(rename = "job")]
    _job: Job,
}

#[test]
fn a_plain_value_wrapper_does_not_remove_flattened_entries() {
    let err = from_iter_nested::<_, _, BTreeMap<String, WrappedJob>>([
        ("BUILD_JOB_KIND", "Run_Shell"),
        ("BUILD_JOB_COMMAND", "echo"),
    ])
    .unwrap_err();
    assert!(err.to_string().contains("missing field `job`"), "{err}");
}

#[test]
fn variant_aliases_and_renames_match_values_verbatim() {
    for kind in ["Run_Shell", "Execute_Shell"] {
        assert_eq!(
            from_iter_nested::<_, _, Job>([("KIND", kind), ("COMMAND", "echo")]).unwrap(),
            Job::Shell {
                command: "echo".into()
            },
        );
    }
}

#[derive(Debug, Deserialize, PartialEq)]
enum External {
    Echo { level: u32 },
}

#[derive(Debug, Deserialize, PartialEq)]
struct ExternalConfig {
    choice: External,
}

#[test]
fn externally_tagged_enums_select_the_variant_from_the_node_value() {
    let structural = [("CHOICE_LEVEL", "7")];
    let scalar_and_child = [("CHOICE", "Echo"), ("CHOICE_LEVEL", "7")];
    let expected = ExternalConfig {
        choice: External::Echo { level: 7 },
    };
    assert_eq!(
        from_iter::<_, _, ExternalConfig>(structural)
            .unwrap_err()
            .to_string(),
        "no variant found"
    );
    assert_eq!(
        from_iter_nested::<_, _, ExternalConfig>(structural)
            .unwrap_err()
            .to_string(),
        "no variant found"
    );
    assert_eq!(
        from_iter::<_, _, ExternalConfig>(scalar_and_child).unwrap(),
        expected
    );
    assert_eq!(
        from_iter_nested::<_, _, ExternalConfig>(scalar_and_child).unwrap(),
        expected
    );
}

#[derive(Debug, Deserialize, PartialEq)]
#[serde(tag = "action_kind", content = "job_content")]
enum Adjacent {
    Run { value: u32 },
}

#[test]
fn tag_and_content_use_the_adjacent_representation() {
    let input = [("ACTION_KIND", "Run"), ("JOB_CONTENT_VALUE", "42")];
    let expected = Adjacent::Run { value: 42 };
    let err = from_iter::<_, _, Adjacent>(input).unwrap_err();
    assert!(
        err.to_string()
            .contains("expected struct variant Adjacent::Run"),
        "{err}"
    );
    assert_eq!(from_iter_nested::<_, _, Adjacent>(input).unwrap(), expected);
}
