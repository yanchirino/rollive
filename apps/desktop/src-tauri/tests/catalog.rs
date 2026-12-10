use rollive_desktop::catalog::{
    Entry, NoArgs, Operation, OperationError, dispatch, dispatch_blocking,
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

struct Ping;

impl Operation<()> for Ping {
    const NAME: &'static str = "ping";
    const DESCRIPTION: &'static str = "Answers pong.";
    type Args = NoArgs;
    type Output = &'static str;

    fn run((): &(), _: NoArgs) -> Result<Self::Output, OperationError> {
        Ok("pong")
    }
}

#[derive(Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
struct AddArgs {
    a: i32,
    b: i32,
}

struct Add;

impl Operation<()> for Add {
    const NAME: &'static str = "add";
    const DESCRIPTION: &'static str = "Adds two numbers.";
    const REMOTE: bool = true;
    type Args = AddArgs;
    type Output = i32;

    fn run((): &(), args: AddArgs) -> Result<i32, OperationError> {
        Ok(args.a + args.b)
    }
}

const ENTRIES: &[Entry<()>] = &[Entry::of::<Ping>(), Entry::of::<Add>()];

struct Waits;

impl Operation<()> for Waits {
    const NAME: &'static str = "waits";
    const DESCRIPTION: &'static str = "Waits for async work.";
    type Args = NoArgs;
    type Output = u8;

    fn run((): &(), _: NoArgs) -> Result<u8, OperationError> {
        Ok(tauri::async_runtime::block_on(async { 7 }))
    }
}

static WAITING: &[Entry<()>] = &[Entry::of::<Waits>()];

#[test]
fn blocking_operations_answer_from_an_async_task() {
    let task =
        tauri::async_runtime::spawn(dispatch_blocking(WAITING, (), "waits".into(), json!({})));
    let answer = tauri::async_runtime::block_on(task).unwrap().unwrap();
    assert_eq!(answer, json!(7));
}

#[test]
fn dispatches_by_name() {
    assert_eq!(
        dispatch(ENTRIES, &(), "ping", json!({})).unwrap(),
        json!("pong")
    );
    assert_eq!(
        dispatch(ENTRIES, &(), "add", json!({ "a": 2, "b": 3 })).unwrap(),
        json!(5)
    );
}

#[test]
fn rejects_unknown_operations() {
    let error = dispatch(ENTRIES, &(), "nope", json!({})).unwrap_err();
    assert!(matches!(error, OperationError::Unknown(name) if name == "nope"));
}

#[test]
fn names_the_missing_field() {
    let error = dispatch(ENTRIES, &(), "add", json!({ "a": 2 })).unwrap_err();
    assert!(matches!(error, OperationError::InvalidArgs(_)));
    assert!(error.to_string().contains("missing field `b`"));
}

#[test]
fn entries_carry_description_schema_and_remote_flag() {
    let add = &ENTRIES[1];
    assert_eq!(add.description, "Adds two numbers.");
    assert!(add.remote && !ENTRIES[0].remote);
    let schema = serde_json::to_value((add.args_schema)()).unwrap();
    assert_eq!(schema["required"], json!(["a", "b"]));
}

#[cfg(feature = "ts")]
#[test]
fn operation_map_types_every_operation() {
    let map = rollive_desktop::catalog::operation_map(ENTRIES);
    assert!(map.contains("import type { NoArgs } from './NoArgs';"));
    assert!(map.contains("  ping: { args: NoArgs; result: string };"));
    assert!(map.contains("  add: { args: AddArgs; result: number };"));
    assert!(map.ends_with("export type Operation = keyof OperationMap;\n"));
}

#[test]
fn app_operations_have_unique_names_and_object_arguments() {
    let mut names: Vec<_> = rollive_desktop::catalog::OPERATIONS
        .iter()
        .map(|op| op.name)
        .collect();
    names.sort_unstable();
    let count = names.len();
    names.dedup();
    assert_eq!(names.len(), count);
    for op in rollive_desktop::catalog::OPERATIONS {
        assert!(!op.description.is_empty(), "{} has no description", op.name);
        let schema = serde_json::to_value((op.args_schema)()).unwrap();
        assert_eq!(schema["type"], "object", "{} takes no object", op.name);
    }
}
