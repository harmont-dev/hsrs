#[hsrs::value_type]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[hsrs::module(value_types(Point))]
mod example {
    #[hsrs::data_type]
    pub struct Example { val: i32 }
    impl Example {
        #[hsrs::function]
        pub fn new() -> Self { Self { val: 0 } }
    }
}

fn main() {}
