module Main where

import Control.Monad.IO.Class (liftIO)
import Data.Int (Int64)
import System.Console.Haskeline
import Text.Read (readMaybe)

import QuectoVm

main :: IO ()
main = do
  vm <- new
  putStrLn "QuectoVM REPL — a Haskell frontend for a Rust computation engine"
  putStrLn "Powered by hsrs  ·  type :help for commands, :quit to exit"
  putStrLn ""
  runInputT defaultSettings (loop vm)

loop :: QuectoVm -> InputT IO ()
loop vm = do
  input <- getInputLine "quecto> "
  case input of
    Nothing      -> pure ()
    Just ":quit" -> pure ()
    Just ":q"    -> pure ()
    Just ":help" -> do
      outputStrLn "  <a> + <b>    addition"
      outputStrLn "  <a> - <b>    subtraction"
      outputStrLn "  <a> * <b>    multiplication"
      outputStrLn "  <a> / <b>    safe division (reports errors)"
      outputStrLn "  :quit        exit"
      loop vm
    Just line -> do
      result <- liftIO (eval vm line)
      outputStrLn result
      loop vm

eval :: QuectoVm -> String -> IO String
eval vm line = case words line of
  [a, op, b] | Just pair <- parsePair a b -> evalOp vm op pair
  _ -> pure "? try: 6 * 7  (type :help for commands)"

evalOp :: QuectoVm -> String -> (Int64, Int64) -> IO String
evalOp vm op (x, y) = do
  store vm Reg0 x
  store vm Reg1 y
  case op of
    "+" -> do add vm Reg0 Reg1; show <$> load vm Reg0
    "-" -> do sub vm Reg0 Reg1; show <$> load vm Reg0
    "*" -> do mul vm Reg0 Reg1; show <$> load vm Reg0
    "/" -> do
      result <- safeDiv vm Reg0 Reg1
      pure $ case result of
        Right val -> show val
        Left _    -> "error: division by zero"
    _   -> pure $ "? unknown operator: " ++ op

parsePair :: String -> String -> Maybe (Int64, Int64)
parsePair a b = (,) <$> readMaybe a <*> readMaybe b
