module Hsrs.Runtime
  ( -- * Borsh buffer FFI
    BorshBufferRaw
  , fromBorshBuffer
    -- * Borsh argument marshalling
  , withBorshArg
    -- * Exceptions
  , HsrsDeserialiseError(..)
    -- * Re-exports from Codec.Borsh
  , BorshSize
  , ToBorsh
  , FromBorsh
  , AsStruct(..)
  , serialiseBorsh
  , deserialiseBorsh
    -- * Re-exports for generated code
  , Text
  ) where

import Codec.Borsh (AsStruct(..), BorshSize, FromBorsh, ToBorsh, deserialiseBorsh, serialiseBorsh)
import Control.Exception (Exception, throwIO)
import Data.Text (Text)
import Data.ByteString (packCStringLen, useAsCStringLen)
import qualified Data.ByteString.Lazy as LBS
import Data.Word (Word8, Word64)
import Foreign (FinalizerPtr, Ptr, castPtr, newForeignPtr, withForeignPtr)

data BorshBufferRaw

foreign import ccall "hsrs_borsh_len"  c_hsrsBorshLen  :: Ptr BorshBufferRaw -> IO Word64
foreign import ccall "hsrs_borsh_ptr"  c_hsrsBorshPtr  :: Ptr BorshBufferRaw -> IO (Ptr Word8)
foreign import ccall "&hsrs_borsh_free" c_hsrsBorshFree :: FinalizerPtr BorshBufferRaw

newtype HsrsDeserialiseError = HsrsDeserialiseError String
  deriving (Show)

instance Exception HsrsDeserialiseError

fromBorshBuffer :: FromBorsh a => Ptr BorshBufferRaw -> IO a
fromBorshBuffer bufPtr = do
  fp <- newForeignPtr c_hsrsBorshFree bufPtr
  withForeignPtr fp $ \p -> do
    len <- c_hsrsBorshLen p
    dataPtr <- c_hsrsBorshPtr p
    bs <- packCStringLen (castPtr dataPtr, fromIntegral len)
    case deserialiseBorsh (LBS.fromStrict bs) of
      Left err -> throwIO (HsrsDeserialiseError (show err))
      Right val -> pure val

withBorshArg :: ToBorsh a => a -> (Ptr Word8 -> Word64 -> IO b) -> IO b
withBorshArg val f =
  useAsCStringLen (LBS.toStrict (serialiseBorsh val)) $ \(ptr, len) ->
    f (castPtr ptr) (fromIntegral len)
