

pub struct Signal<T> {
    connections: Vec<dyn Fn(T)>
}

impl Signal {
    pub fn fire(&self) {
        

    }
}

