#[hsrs::module(bogus = true)]
mod m {
    #[hsrs::data_type]
    pub struct T { x: i32 }
    impl T {
        #[hsrs::function]
        pub fn new() -> Self { Self { x: 0 } }
    }
}

fn main() {}
