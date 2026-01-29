import "./style.css";
// import typescriptLogo from "./typescript.svg";
// import viteLogo from "/vite.svg";
// import { setupCounter } from "./counter.ts";
import * as elect_simulation from "../pkg";

const width = 800;
const height = 800;
const radis = 5;
const canvas = document.getElementById("canvas")! as HTMLCanvasElement;

canvas.width = width;
canvas.height = height;

const ctx = canvas.getContext("2d")!;

const simlator = new elect_simulation.Simulator(width, height, radis);

canvas.addEventListener("contextmenu", (event) => {
  event.preventDefault();
});

canvas.addEventListener("mousedown", (event) => {
  event.preventDefault();

  var x = event.clientX;
  var y = event.clientY;
  var rect = canvas.getBoundingClientRect();
  x -= rect.left;
  y -= rect.top;

  const ty =
    event.button === 0
      ? elect_simulation.Ty.Negative
      : elect_simulation.Ty.Positive;

  simlator.addElect(x, y, ty);
});

const render = () => {
  ctx.clearRect(0, 0, width, height);

  simlator.getList().forEach((elect) => {
    ctx.beginPath();
    ctx.arc(elect.x, elect.y, radis, 0, Math.PI * 2);
    ctx.fillStyle = elect.ty === elect_simulation.Ty.Negative ? "red" : "blue";
    ctx.fill();
  });

  simlator.update();
  requestAnimationFrame(render);
};

render();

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
