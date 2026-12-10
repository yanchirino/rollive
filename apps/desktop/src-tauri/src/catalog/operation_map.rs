use std::collections::BTreeMap;
use std::fmt::Write;

use super::Entry;

/// `OperationMap.ts`: every operation's name with its argument and result types.
pub fn operation_map<C>(entries: &[Entry<C>]) -> String {
    let bindings: Vec<_> = entries
        .iter()
        .map(|entry| (entry.name, (entry.binding)()))
        .collect();
    let imports: BTreeMap<_, _> = bindings
        .iter()
        .flat_map(|(_, binding)| &binding.imports)
        .map(|dependency| {
            (
                &dependency.ts_name,
                dependency.output_path.with_extension(""),
            )
        })
        .collect();
    let mut file = String::new();
    for (name, path) in imports {
        let _ = writeln!(
            file,
            "import type {{ {name} }} from './{}';",
            path.display()
        );
    }
    file.push_str("\nexport type OperationMap = {\n");
    for (name, binding) in &bindings {
        let _ = writeln!(
            file,
            "  {name}: {{ args: {}; result: {} }};",
            binding.args, binding.output
        );
    }
    file.push_str("};\n\nexport type Operation = keyof OperationMap;\n");
    file
}
