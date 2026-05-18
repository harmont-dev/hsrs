/// A minimal virtual machine with two registers and four arithmetic operations.
///
/// Demonstrates every hsrs feature: enumerations, value types, opaque data
/// types, and functions with primitive, `Result`, and `Option` returns.
#[hsrs::module(safety = unsafe)]
mod quecto_vm {
    /// CPU register identifiers.
    ///
    /// QuectoVM has two general-purpose registers.
    #[derive(Debug, PartialEq, Eq)]
    #[hsrs::enumeration]
    pub enum Register {
        /// First general-purpose register.
        Reg0,
        /// Second general-purpose register.
        Reg1,
    }

    /// An error produced by the VM.
    #[derive(Debug, PartialEq, Eq)]
    #[hsrs::value_type]
    pub struct VmError {
        /// Numeric error code (1 = division by zero).
        pub code: u32,
    }

    #[hsrs::data_type]
    pub struct QuectoVm {
        registers: [i64; 2],
    }

    impl QuectoVm {
        /// Creates a new VM with zeroed registers.
        #[hsrs::function]
        pub fn new() -> Self {
            Self { registers: [0, 0] }
        }

        /// Writes `v` into register `r`.
        #[hsrs::function]
        pub fn store(&mut self, r: Register, v: i64) {
            self.registers[r as usize] = v;
        }

        /// Reads the value in register `r`.
        #[hsrs::function]
        pub fn load(&self, r: Register) -> i64 {
            self.registers[r as usize]
        }

        /// Adds register `b` into register `a` (a += b).
        #[hsrs::function]
        pub fn add(&mut self, a: Register, b: Register) {
            self.registers[a as usize] += self.registers[b as usize];
        }

        /// Subtracts register `b` from register `a` (a -= b).
        #[hsrs::function]
        pub fn sub(&mut self, a: Register, b: Register) {
            self.registers[a as usize] -= self.registers[b as usize];
        }

        /// Multiplies register `a` by register `b` (a *= b).
        #[hsrs::function]
        pub fn mul(&mut self, a: Register, b: Register) {
            self.registers[a as usize] *= self.registers[b as usize];
        }

        /// Divides register `a` by register `b`, returning an error on division by zero.
        ///
        /// Demonstrates `Result<T, E>` → `Either E T` mapping across the FFI boundary.
        #[hsrs::function(safe)]
        pub fn safe_div(&mut self, a: Register, b: Register) -> Result<i64, VmError> {
            let divisor = self.registers[b as usize];
            if divisor == 0 {
                Err(VmError { code: 1 })
            } else {
                let result = self.registers[a as usize] / divisor;
                self.registers[a as usize] = result;
                Ok(result)
            }
        }

        /// Returns the register value if non-zero, nothing otherwise.
        ///
        /// Demonstrates `Option<T>` → `Maybe T` mapping across the FFI boundary.
        #[hsrs::function(safe)]
        pub fn nonzero(&self, r: Register) -> Option<i64> {
            let val = self.registers[r as usize];
            if val != 0 { Some(val) } else { None }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic() {
        let mut vm = quecto_vm::QuectoVm::new();
        vm.store(Register::Reg0, 6);
        vm.store(Register::Reg1, 7);
        vm.mul(Register::Reg0, Register::Reg1);
        assert_eq!(vm.load(Register::Reg0), 42);
    }

    #[test]
    fn safe_div_by_zero() {
        let mut vm = quecto_vm::QuectoVm::new();
        vm.store(Register::Reg0, 10);
        vm.store(Register::Reg1, 0);
        let result = vm.safe_div(Register::Reg0, Register::Reg1);
        assert_eq!(result, Err(VmError { code: 1 }));
    }

    #[test]
    fn nonzero_returns_none_for_zero() {
        let vm = quecto_vm::QuectoVm::new();
        assert_eq!(vm.nonzero(Register::Reg0), None);
    }

    #[test]
    fn nonzero_returns_some_for_nonzero() {
        let mut vm = quecto_vm::QuectoVm::new();
        vm.store(Register::Reg0, 42);
        assert_eq!(vm.nonzero(Register::Reg0), Some(42));
    }
}
