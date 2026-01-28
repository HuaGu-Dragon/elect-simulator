import "./style.css";
// import typescriptLogo from "./typescript.svg";
// import viteLogo from "/vite.svg";
// import { setupCounter } from "./counter.ts";
import * as elect_simulation from "../pkg";

const width = 400;
const heigh = 400;
const canvas = document.getElementById("canvas");
if (canvas instanceof HTMLCanvasElement) {
  canvas.width = width;
  canvas.height = heigh;

  const ctx = canvas.getContext("2d");

  const render = () => {
    ctx?.clearRect(0, 0, width, heigh);

    ctx?.fillText(elect_simulation.hello(), width / 2, heigh / 2);
  };

  render();
}

// document.querySelector<HTMLDivElement>("#app")!.innerHTML = `
//   <div>
//     <a href="https://vite.dev" target="_blank">
//       <img src="${viteLogo}" class="logo" alt="Vite logo" />
//     </a>
//     <a href="https://www.typescriptlang.org/" target="_blank">
//       <img src="${typescriptLogo}" class="logo vanilla" alt="TypeScript logo" />
//     </a>
//     <h1>Vite + TypeScript</h1>
//     <div class="card">
//       <button id="counter" type="button"></button>
//     </div>
//     <p class="read-the-docs">
//       Click on the Vite and TypeScript logos to learn more
//     </p>
//   </div>
// `;

// setupCounter(document.querySelector<HTMLButtonElement>("#counter")!);
