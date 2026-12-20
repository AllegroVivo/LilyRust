use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::ptr;
use std::sync::{LazyLock, Mutex};

#[derive(Copy, Clone, Debug)]
pub struct Symbol(&'static str);

static TABLE: LazyLock<Mutex<HashSet<&'static str>>> = LazyLock::new(Default::default);

impl Symbol {
    /// The symbol named `name`. The name is added to the table the first time.
    pub fn new(name: &str) -> Symbol {
        let mut table = TABLE.lock().expect("nothing panics while holding the table");
        if let Some(&interned) = table.get(name) {
            return Symbol(interned);
        }
        let interned: &'static str = Box::leak(name.into());
        table.insert(interned);
        Symbol(interned)
    }

    pub fn name(self) -> &'static str {
        self.0
    }
}

impl PartialEq for Symbol {
    fn eq(&self, other: &Symbol) -> bool {
        ptr::eq(self.0, other.0)
    }
}

impl Eq for Symbol {}

impl Hash for Symbol {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.as_ptr().hash(state)
    }
}
