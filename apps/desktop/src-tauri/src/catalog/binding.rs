use ts_rs::{Dependency, TS, TypeVisitor};

/// The TypeScript names of an operation's arguments and result, with the files they come from.
#[derive(Debug)]
pub struct Binding {
    pub args: String,
    pub output: String,
    pub imports: Vec<Dependency>,
}

impl Binding {
    pub fn of<A: TS + 'static, O: TS + 'static>() -> Self {
        let mut imports = Imports(Vec::new());
        imports.visit::<A>();
        imports.visit::<O>();
        Self {
            args: A::name(),
            output: O::name(),
            imports: imports.0,
        }
    }
}

/// Collects the exported types a name mentions, looking inside wrappers such as `Vec` or `Option`.
struct Imports(Vec<Dependency>);

impl TypeVisitor for Imports {
    fn visit<T: TS + 'static + ?Sized>(&mut self) {
        match Dependency::from_ty::<T>() {
            Some(dependency) => self.0.push(dependency),
            None => T::visit_generics(self),
        }
    }
}
