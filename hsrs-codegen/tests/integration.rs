#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::nursery,
    clippy::cargo,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::missing_docs_in_private_items,
    clippy::exhaustive_enums,
    clippy::exhaustive_structs,
    clippy::indexing_slicing,
    clippy::shadow_reuse,
    clippy::shadow_same,
    clippy::shadow_unrelated
)]

use hsrs_codegen::{haskell, parser};

fn source_to_haskell(src: &str) -> String {
    let parsed = parser::parse_str(src).expect("parse failed");
    haskell::generate(&parsed, "Bindings")
}

fn source_to_haskell_with_module(src: &str, module_name: &str) -> String {
    let parsed = parser::parse_str(src).expect("parse failed");
    haskell::generate(&parsed, module_name)
}

#[test]
fn minimal_module_round_trip() {
    let src = r#"
        #[hsrs::module]
        mod counter {
            #[hsrs::data_type]
            pub struct Counter {
                val: i64,
            }

            impl Counter {
                #[hsrs::function]
                pub fn new() -> Self {
                    Self { val: 0 }
                }

                #[hsrs::function]
                pub fn get(&self) -> i64 {
                    self.val
                }

                #[hsrs::function]
                pub fn increment(&mut self) {
                    self.val += 1;
                }
            }
        }
    "#;
    insta::assert_snapshot!(source_to_haskell(src));
}

#[test]
fn full_featured_round_trip() {
    let src = r#"
        /// Direction of movement.
        #[derive(Debug, PartialEq, Eq)]
        #[hsrs::enumeration]
        pub enum Direction {
            North,
            South,
            East,
            West,
        }

        /// A 2D position.
        #[derive(Debug, PartialEq, Eq)]
        #[hsrs::value_type]
        pub struct Position {
            pub x: i32,
            pub y: i32,
        }

        /// Error from the navigator.
        #[hsrs::value_type]
        pub struct NavError {
            pub code: u32,
        }

        /// Navigation engine.
        #[hsrs::module(value_types(Position, NavError))]
        mod navigator {
            #[hsrs::data_type]
            pub struct Navigator {
                x: i32,
                y: i32,
            }

            impl Navigator {
                /// Create a navigator at origin.
                #[hsrs::function]
                pub fn new() -> Self {
                    Self { x: 0, y: 0 }
                }

                /// Move in a direction.
                #[hsrs::function]
                pub fn go(&mut self, dir: Direction) { }

                /// Get current position.
                #[hsrs::function]
                pub fn position(&self) -> Position {
                    Position { x: self.x, y: self.y }
                }

                /// Try to teleport, may fail.
                #[hsrs::function]
                pub fn teleport(&mut self, target: Position) -> Result<Position, NavError> {
                    Ok(target)
                }

                /// Find something at current position.
                #[hsrs::function]
                pub fn find(&self) -> Option<i64> {
                    None
                }
            }
        }
    "#;
    insta::assert_snapshot!(source_to_haskell(src));
}

#[test]
fn safety_annotations_round_trip() {
    let src = r#"
        #[hsrs::module(safety = unsafe)]
        mod fast {
            #[hsrs::data_type]
            pub struct Fast { x: i32 }
            impl Fast {
                #[hsrs::function]
                pub fn new() -> Self { Self { x: 0 } }

                #[hsrs::function]
                pub fn get(&self) -> i32 { self.x }

                #[hsrs::function(safe)]
                pub fn slow_get(&self) -> i32 { self.x }

                #[hsrs::function(interruptible)]
                pub fn blocking(&mut self) -> i32 { 0 }
            }
        }
    "#;
    insta::assert_snapshot!(source_to_haskell(src));
}

#[test]
fn enum_only_output() {
    let src = r#"
        #[derive(PartialEq)]
        #[hsrs::enumeration]
        pub enum Flag {
            Off,
            On,
        }
    "#;
    insta::assert_snapshot!(source_to_haskell(src));
}

#[test]
fn value_type_only_output() {
    let src = r#"
        #[derive(Debug, PartialEq, PartialOrd, Ord)]
        #[hsrs::value_type]
        pub struct Color {
            pub r: u8,
            pub g: u8,
            pub b: u8,
        }
    "#;
    insta::assert_snapshot!(source_to_haskell(src));
}

#[test]
fn multiple_modules_round_trip() {
    let src = r#"
        #[hsrs::module]
        mod alpha {
            #[hsrs::data_type]
            pub struct Alpha { x: i32 }
            impl Alpha {
                #[hsrs::function]
                pub fn new() -> Self { Self { x: 0 } }
            }
        }

        #[hsrs::module]
        mod beta {
            #[hsrs::data_type]
            pub struct Beta { y: u64 }
            impl Beta {
                #[hsrs::function]
                pub fn new() -> Self { Self { y: 0 } }
                #[hsrs::function]
                pub fn get(&self) -> u64 { self.y }
            }
        }
    "#;
    insta::assert_snapshot!(source_to_haskell(src));
}

#[test]
fn borsh_module_imports_hsrs_runtime() {
    let src = r#"
        #[hsrs::value_type]
        pub struct State {
            pub x: i32,
        }

        #[hsrs::module(value_types(State))]
        mod engine {
            #[hsrs::data_type]
            pub struct Engine { x: i32 }
            impl Engine {
                #[hsrs::function]
                pub fn new() -> Self { Self { x: 0 } }

                #[hsrs::function]
                pub fn get(&self) -> State {
                    State { x: self.x }
                }
            }
        }
    "#;
    insta::assert_snapshot!(source_to_haskell(src));
}

#[test]
fn borsh_param_uses_with_borsh_arg() {
    let src = r#"
        #[hsrs::value_type]
        pub struct Config {
            pub level: u32,
        }

        #[hsrs::module(value_types(Config))]
        mod engine {
            #[hsrs::data_type]
            pub struct Engine { x: i32 }
            impl Engine {
                #[hsrs::function]
                pub fn new() -> Self { Self { x: 0 } }

                #[hsrs::function]
                pub fn apply(&mut self, config: Config) {}
            }
        }
    "#;
    insta::assert_snapshot!(source_to_haskell(src));
}

#[test]
fn string_type_round_trip() {
    let src = r#"
        #[hsrs::module]
        mod db {
            #[hsrs::data_type]
            pub struct Db { x: i32 }
            impl Db {
                #[hsrs::function]
                pub fn new() -> Self { Self { x: 0 } }
                #[hsrs::function]
                pub fn name(&self) -> String { String::new() }
                #[hsrs::function]
                pub fn set_name(&mut self, name: String) {}
            }
        }
    "#;
    insta::assert_snapshot!(source_to_haskell(src));
}

#[test]
fn vec_type_round_trip() {
    let src = r#"
        #[hsrs::value_type]
        pub struct Point { pub x: i32, pub y: i32 }

        #[hsrs::module(value_types(Point))]
        mod canvas {
            #[hsrs::data_type]
            pub struct Canvas { x: i32 }
            impl Canvas {
                #[hsrs::function]
                pub fn new() -> Self { Self { x: 0 } }
                #[hsrs::function]
                pub fn points(&self) -> Vec<Point> {}
                #[hsrs::function]
                pub fn add_points(&mut self, pts: Vec<Point>) {}
                #[hsrs::function]
                pub fn counts(&self) -> Vec<u64> {}
            }
        }
    "#;
    insta::assert_snapshot!(source_to_haskell(src));
}

#[test]
fn kitchen_sink_all_types() {
    let src = r#"
        #[hsrs::enumeration]
        pub enum Status { Active, Inactive, Pending }

        #[hsrs::value_type]
        pub struct Config {
            pub max_size: u64,
        }

        #[hsrs::value_type]
        pub struct Error {
            pub code: u32,
        }

        #[hsrs::module(value_types(Config, Error))]
        mod engine {
            #[hsrs::data_type]
            pub struct Engine { x: i32 }

            impl Engine {
                #[hsrs::function]
                pub fn new(config: Config) -> Self { Self { x: 0 } }

                #[hsrs::function]
                pub fn status(&self) -> Status {}

                #[hsrs::function]
                pub fn items(&self) -> Vec<u64> {}

                #[hsrs::function]
                pub fn name(&self) -> String {}

                #[hsrs::function]
                pub fn set_name(&mut self, name: String) {}

                #[hsrs::function]
                pub fn process(&mut self, items: Vec<Config>) -> Result<u64, Error> {}

                #[hsrs::function]
                pub fn find(&self, id: u64) -> Option<Config> {}
            }
        }
    "#;
    insta::assert_snapshot!(source_to_haskell(src));
}

#[test]
fn multiple_modules_in_one_file() {
    let src = r#"
        #[hsrs::module]
        mod alpha {
            #[hsrs::data_type]
            pub struct Alpha { x: i32 }
            impl Alpha {
                #[hsrs::function]
                pub fn new() -> Self { Self { x: 0 } }
            }
        }

        #[hsrs::module]
        mod beta {
            #[hsrs::data_type]
            pub struct Beta { y: i32 }
            impl Beta {
                #[hsrs::function]
                pub fn new() -> Self { Self { y: 0 } }
            }
        }
    "#;
    insta::assert_snapshot!(source_to_haskell(src));
}

#[test]
fn string_in_value_type_field() {
    let src = r#"
        #[hsrs::value_type]
        pub struct Person {
            pub name: String,
            pub age: u32,
        }

        #[hsrs::module(value_types(Person))]
        mod db {
            #[hsrs::data_type]
            pub struct Db { x: i32 }
            impl Db {
                #[hsrs::function]
                pub fn new() -> Self { Self { x: 0 } }
                #[hsrs::function]
                pub fn get_person(&self) -> Person {}
            }
        }
    "#;
    insta::assert_snapshot!(source_to_haskell(src));
}

#[test]
fn vec_in_value_type_field() {
    let src = r#"
        #[hsrs::value_type]
        pub struct Batch {
            pub items: Vec<u32>,
            pub label: String,
        }

        #[hsrs::module(value_types(Batch))]
        mod proc {
            #[hsrs::data_type]
            pub struct Proc { x: i32 }
            impl Proc {
                #[hsrs::function]
                pub fn new() -> Self { Self { x: 0 } }
                #[hsrs::function]
                pub fn run(&mut self, b: Batch) {}
            }
        }
    "#;
    insta::assert_snapshot!(source_to_haskell(src));
}

#[test]
fn custom_module_name_in_output() {
    let src = r#"
        #[hsrs::enumeration]
        pub enum Dir { Up, Down }
    "#;
    insta::assert_snapshot!(source_to_haskell_with_module(src, "MyApp.FFI.Bindings"));
}

#[test]
fn empty_source_round_trip() {
    insta::assert_snapshot!(source_to_haskell(""));
}

#[test]
fn module_with_all_method_kinds() {
    let src = r#"
        #[hsrs::module]
        mod engine {
            #[hsrs::data_type]
            pub struct Engine { val: i64 }
            impl Engine {
                #[hsrs::function]
                pub fn new() -> Self { Self { val: 0 } }
                #[hsrs::function]
                pub fn get(&self) -> i64 { self.val }
                #[hsrs::function]
                pub fn set(&mut self, v: i64) { self.val = v; }
                #[hsrs::function]
                pub fn ping(&self) {}
                #[hsrs::function]
                pub fn reset(&mut self) { self.val = 0; }
            }
        }
    "#;
    insta::assert_snapshot!(source_to_haskell(src));
}

#[test]
fn module_with_borsh_param_no_borsh_return() {
    let src = r#"
        #[hsrs::value_type]
        pub struct Config { pub level: u32 }

        #[hsrs::module(value_types(Config))]
        mod srv {
            #[hsrs::data_type]
            pub struct Srv { x: i32 }
            impl Srv {
                #[hsrs::function]
                pub fn new() -> Self { Self { x: 0 } }
                #[hsrs::function]
                pub fn apply(&mut self, c: Config) {}
            }
        }
    "#;
    insta::assert_snapshot!(source_to_haskell(src));
}

#[test]
fn mixed_safety_with_borsh() {
    let src = r#"
        #[hsrs::value_type]
        pub struct V { pub x: i32 }

        #[hsrs::module(value_types(V), safety = unsafe)]
        mod fast {
            #[hsrs::data_type]
            pub struct Fast { x: i32 }
            impl Fast {
                #[hsrs::function]
                pub fn new() -> Self { Self { x: 0 } }
                #[hsrs::function]
                pub fn snap(&self) -> V { V { x: self.x } }
                #[hsrs::function(safe)]
                pub fn slow_snap(&self) -> V { V { x: self.x } }
            }
        }
    "#;
    insta::assert_snapshot!(source_to_haskell(src));
}

#[test]
fn enum_and_value_type_in_same_function() {
    let src = r#"
        #[hsrs::enumeration]
        pub enum Mode { Fast, Slow }

        #[hsrs::value_type]
        pub struct Cfg { pub timeout: u64 }

        #[hsrs::module(value_types(Cfg))]
        mod app {
            #[hsrs::data_type]
            pub struct App { x: i32 }
            impl App {
                #[hsrs::function]
                pub fn new() -> Self { Self { x: 0 } }
                #[hsrs::function]
                pub fn configure(&mut self, m: Mode, c: Cfg) {}
            }
        }
    "#;
    insta::assert_snapshot!(source_to_haskell(src));
}

#[test]
fn result_with_value_type_ok_and_err() {
    let src = r#"
        #[hsrs::value_type]
        pub struct Good { pub val: i64 }

        #[hsrs::value_type]
        pub struct Bad { pub code: u32 }

        #[hsrs::module(value_types(Good, Bad))]
        mod op {
            #[hsrs::data_type]
            pub struct Op { x: i32 }
            impl Op {
                #[hsrs::function]
                pub fn new() -> Self { Self { x: 0 } }
                #[hsrs::function]
                pub fn run(&self) -> Result<Good, Bad> { Ok(Good { val: 1 }) }
            }
        }
    "#;
    insta::assert_snapshot!(source_to_haskell(src));
}

#[test]
fn haddock_on_all_item_types() {
    let src = r#"
        /// The direction enum.
        #[hsrs::enumeration]
        pub enum Dir { Up, Down }

        /// A coordinate.
        #[hsrs::value_type]
        pub struct Pos { pub x: i32 }

        /// The nav module.
        #[hsrs::module(value_types(Pos))]
        mod nav {
            #[hsrs::data_type]
            pub struct Nav { x: i32 }
            impl Nav {
                /// Create a new navigator.
                #[hsrs::function]
                pub fn new() -> Self { Self { x: 0 } }
            }
        }
    "#;
    insta::assert_snapshot!(source_to_haskell(src));
}

#[test]
fn types_inside_module() {
    let src = r#"
        #[hsrs::module]
        mod engine {
            #[derive(Debug, PartialEq, Eq)]
            #[hsrs::enumeration]
            pub enum Mode { Fast, Slow }

            #[hsrs::value_type]
            pub struct Config { pub level: u32 }

            #[hsrs::data_type]
            pub struct Engine { x: i32 }
            impl Engine {
                #[hsrs::function]
                pub fn new() -> Self { Self { x: 0 } }
                #[hsrs::function]
                pub fn set_mode(&mut self, m: Mode) {}
                #[hsrs::function]
                pub fn get_config(&self) -> Config { Config { level: 0 } }
                #[hsrs::function]
                pub fn try_it(&self) -> Result<i64, Config> { Ok(0) }
            }
        }
    "#;
    insta::assert_snapshot!(source_to_haskell(src));
}
