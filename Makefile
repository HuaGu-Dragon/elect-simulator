build:
	cd ./elect_simulation_wasm && wasm-pack build --release --out-dir ../elect_simulation_web/pkg

run: build
	cd ./elect_simulation_web && pnpm run dev
