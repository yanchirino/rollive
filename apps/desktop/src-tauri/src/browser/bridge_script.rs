use rollive_scene::PagePermission;

use super::page_call::PAGE_METHODS;
use super::page_request::PAGE_REQUEST_PREFIX;

/// The global object pages script the studio through.
pub const BRIDGE_GLOBAL: &str = "rolliveStudio";
const READY_EVENT: &str = "rolliveStudioReady";

/// Defines `window.rolliveStudio` with the methods `permission` unlocks. Calls leave the page as
/// console lines, the only channel back from a page without code in its renderer process, and
/// their answers come back through `answer_script`.
pub fn bridge_script(permission: PagePermission) -> String {
    let methods: Vec<String> = PAGE_METHODS
        .iter()
        .filter(|(_, _, call)| call.required() <= permission)
        .map(|(name, arg, _)| {
            let arg = arg.map_or_else(|| "null".to_owned(), quoted);
            format!("[{},{arg}]", quoted(name))
        })
        .collect();
    format!(
        "(()=>{{const answers=new Map();let next=0;const level={level};\
         const studio={{getControlLevel:(callback)=>callback(level),\
         __answer:(id,value)=>{{const callback=answers.get(id);answers.delete(id);\
         if(callback)callback(value);}}}};\
         for(const [name,arg] of [{methods}]){{studio[name]=(...params)=>{{\
         const callback=typeof params[params.length-1]==='function'?params.pop():undefined;\
         next+=1;if(callback)answers.set(next,callback);\
         const request={{id:next,call:name}};if(arg)request[arg]=params[0];\
         console.log({prefix}+JSON.stringify(request));}};}}\
         window.{BRIDGE_GLOBAL}=studio;window.dispatchEvent(new Event({ready}));}})();",
        level = permission.level(),
        methods = methods.join(","),
        prefix = quoted(PAGE_REQUEST_PREFIX),
        ready = quoted(READY_EVENT),
    )
}

/// Hands `value` to the callback the page passed with request `id`.
pub fn answer_script(id: u64, value: &serde_json::Value) -> String {
    format!("window.{BRIDGE_GLOBAL}&&window.{BRIDGE_GLOBAL}.__answer({id},{value});")
}

fn quoted(text: &str) -> String {
    serde_json::Value::from(text).to_string()
}
