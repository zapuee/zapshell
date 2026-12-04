
// Current implementation: Currently no disconnect feature
// Plans: connect returns a cid (connection id), another method "disconnect" will require that cid
// to disconnect a connection

#[derive(Default)]
pub struct Signal<T> {
    connections: Vec<Box<dyn Fn(&T)>>
}

impl<T> Signal<T> {
    pub fn fire(&self, params: &T) {
        for callback in &self.connections {
            callback(params)
        }
    }
    pub fn connect<F: Fn(&T) + 'static>(&mut self, callback: F) {
        self.connections.push(Box::new(callback));
    }
    // pub fn disconnect
    // pub fn disconnect_all
}

// Box: Puts a literal onto the heap, returning the reference to it
// What does this do? It allows you to group varying sized values by using the pointer's size as the
// similiarity to allow that to be accepted by the compiler

// 'static: A lifetime that lets underlying data live until the end of the program
// What does this do? It helps users safely avoid problems regarding short lifetimes and ownership, It tells the
// linter to warn the user to keep the reference valid until the owning variable is dropped or until
// the program is finished

// dyn: erases the data type pointer and implements a vtable(virtual method table) during compile
// time containing data

#[test]
fn test() {
    let mut this_signal: Signal<u32> = Signal::default();
    this_signal.connect(|v| {
        println!("{}", v);
    });
    this_signal.fire(&67);
    println!("ran");
}
