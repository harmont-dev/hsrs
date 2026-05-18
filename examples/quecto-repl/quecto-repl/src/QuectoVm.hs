{-# LANGUAGE PatternSynonyms #-}
{-# LANGUAGE GeneralizedNewtypeDeriving #-}
{-# LANGUAGE DeriveGeneric #-}
{-# LANGUAGE DerivingVia #-}

module QuectoVm where

import Foreign
import Foreign.C.Types
import Data.Int
import Data.Word
import GHC.Generics (Generic)
import Hsrs.Runtime

-- | CPU register identifiers.
--
-- QuectoVM has two general-purpose registers.
newtype Register = Register Word8
  deriving (Eq, Show, Storable)
  deriving (BorshSize, ToBorsh, FromBorsh) via Word8

pattern Reg0 :: Register
pattern Reg0 = Register 0

pattern Reg1 :: Register
pattern Reg1 = Register 1

-- | An error produced by the VM.
data VmError = VmError
  { vmErrorCode :: Word32
  } deriving (Generic, Eq, Show)
  deriving (BorshSize, ToBorsh, FromBorsh) via AsStruct VmError

-- | A minimal virtual machine with two registers and four arithmetic operations.
--
-- Demonstrates every hsrs feature: enumerations, value types, opaque data
-- types, and functions with primitive, `Result`, and `Option` returns.
data QuectoVmRaw

newtype QuectoVm = QuectoVm (ForeignPtr QuectoVmRaw)

foreign import ccall unsafe "quecto_vm_new" c_quectoVmNew :: IO (Ptr QuectoVmRaw)
foreign import ccall unsafe "quecto_vm_store" c_quectoVmStore :: Ptr QuectoVmRaw -> Word8 -> Int64 -> IO ()
foreign import ccall unsafe "quecto_vm_load" c_quectoVmLoad :: Ptr QuectoVmRaw -> Word8 -> IO Int64
foreign import ccall unsafe "quecto_vm_add" c_quectoVmAdd :: Ptr QuectoVmRaw -> Word8 -> Word8 -> IO ()
foreign import ccall unsafe "quecto_vm_sub" c_quectoVmSub :: Ptr QuectoVmRaw -> Word8 -> Word8 -> IO ()
foreign import ccall unsafe "quecto_vm_mul" c_quectoVmMul :: Ptr QuectoVmRaw -> Word8 -> Word8 -> IO ()
foreign import ccall safe "quecto_vm_safe_div" c_quectoVmSafeDiv :: Ptr QuectoVmRaw -> Word8 -> Word8 -> IO (Ptr BorshBufferRaw)
foreign import ccall safe "quecto_vm_nonzero" c_quectoVmNonzero :: Ptr QuectoVmRaw -> Word8 -> IO (Ptr BorshBufferRaw)
foreign import ccall "&quecto_vm_free" c_quectoVmFree :: FinalizerPtr QuectoVmRaw


-- | Creates a new VM with zeroed registers.
new :: IO QuectoVm
new = do
  ptr <- c_quectoVmNew
  fp <- newForeignPtr c_quectoVmFree ptr
  pure (QuectoVm fp)

-- | Writes `v` into register `r`.
store :: QuectoVm -> Register -> Int64 -> IO ()
store (QuectoVm fp) r v = withForeignPtr fp $ \ptr -> c_quectoVmStore ptr (let (Register r') = r in r') v

-- | Reads the value in register `r`.
load :: QuectoVm -> Register -> IO Int64
load (QuectoVm fp) r = withForeignPtr fp $ \ptr -> c_quectoVmLoad ptr (let (Register r') = r in r')

-- | Adds register `b` into register `a` (a += b).
add :: QuectoVm -> Register -> Register -> IO ()
add (QuectoVm fp) a b = withForeignPtr fp $ \ptr -> c_quectoVmAdd ptr (let (Register a') = a in a') (let (Register b') = b in b')

-- | Subtracts register `b` from register `a` (a -= b).
sub :: QuectoVm -> Register -> Register -> IO ()
sub (QuectoVm fp) a b = withForeignPtr fp $ \ptr -> c_quectoVmSub ptr (let (Register a') = a in a') (let (Register b') = b in b')

-- | Multiplies register `a` by register `b` (a *= b).
mul :: QuectoVm -> Register -> Register -> IO ()
mul (QuectoVm fp) a b = withForeignPtr fp $ \ptr -> c_quectoVmMul ptr (let (Register a') = a in a') (let (Register b') = b in b')

-- | Divides register `a` by register `b`, returning an error on division by zero.
--
-- Demonstrates `Result<T, E>` → `Either E T` mapping across the FFI boundary.
safeDiv :: QuectoVm -> Register -> Register -> IO (Either VmError Int64)
safeDiv (QuectoVm fp) a b = withForeignPtr fp $ \ptr ->
  fromBorshBuffer =<< c_quectoVmSafeDiv ptr (let (Register a') = a in a') (let (Register b') = b in b')

-- | Returns the register value if non-zero, nothing otherwise.
--
-- Demonstrates `Option<T>` → `Maybe T` mapping across the FFI boundary.
nonzero :: QuectoVm -> Register -> IO (Maybe Int64)
nonzero (QuectoVm fp) r = withForeignPtr fp $ \ptr ->
  fromBorshBuffer =<< c_quectoVmNonzero ptr (let (Register r') = r in r')
