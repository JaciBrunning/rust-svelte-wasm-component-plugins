set -e

cargo build --release --target=wasm32-unknown-unknown
wasm-tools component new ./target/wasm32-unknown-unknown/release/component1.wasm -o target/component1.wasm
wasm-tools component new ./target/wasm32-unknown-unknown/release/component2.wasm -o target/component2.wasm

npx @bytecodealliance/jco transpile ./target/component1.wasm -o ./frontend-app/static/wasm/ --instantiation async
npx @bytecodealliance/jco transpile ./target/component2.wasm -o ./frontend-app/static/wasm/ --instantiation async
npx @bytecodealliance/jco types ./wit -o ./frontend-app/src/lib/wit --instantiation async
