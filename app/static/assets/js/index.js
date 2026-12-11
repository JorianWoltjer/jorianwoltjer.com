// Welcome animation
const welcome = document.getElementById("welcome");
const fakeCalc = document.querySelector(".fake-calc");
const nav = document.querySelector("header nav ol");
let timeout;
let i = 0;
// OS detection
function getOS() {
  // Mobile is considered Windows, otherwise detect desktop OS
  let userAgent = navigator.userAgent;
  userAgent += (navigator.userAgentData?.platform || navigator.platform);
  userAgent = userAgent.toLowerCase();
  if (userAgent.includes("android") || userAgent.includes("iphone") || userAgent.includes("ipad") || userAgent.includes("win")) {
    return "windows";
  } else if (userAgent.includes("mac")) {
    if (navigator.maxTouchPoints > 0) {
      return "windows";
    }
    return "macos";
  } else if (userAgent.includes("linux")) {
    return "linux";
  }
  return "windows";
}
const os = getOS();
fakeCalc.classList.add(os);
if (os !== "windows") {
  fakeCalc.querySelector("#calc").srcset = ""
  fakeCalc.querySelector("#calc").src = `/img/calc/${os}.png`;
}
fakeCalc.querySelector("#x").addEventListener("click", () => {
  fakeCalc.classList.add("exiting");
  setTimeout(() => {
    fakeCalc.classList.remove("exiting");
    fakeCalc.classList.add("hidden");
  }, 300);
});
fakeCalc.querySelector("#square").addEventListener("click", () => {
  if (os === "windows") {
    location = "ms-calculator://";
  } else if (os === "macos") {
    location = "calc://";
  }
});
fakeCalc.querySelector(".grab-area").addEventListener("pointerdown", (e) => {
  e.preventDefault();
  if (e.button !== 0) return; // Only left click

  const calc = fakeCalc.querySelector("#calc");
  const offsetX = e.clientX - calc.getBoundingClientRect().left;
  const offsetY = e.clientY - calc.getBoundingClientRect().top;

  function move(e) {
    fakeCalc.style.left = `${e.clientX - offsetX}px`;
    fakeCalc.style.top = `${e.clientY - offsetY}px`;
  }
  function moveTouch(e) {
    e.preventDefault();
    e.stopPropagation();
    return move(e.targetTouches[0]);
  }
  function stop() {
    e.target.removeEventListener("touchmove", moveTouch);
    document.removeEventListener("pointermove", move);
    document.removeEventListener("pointerup", stop);
  }

  e.target.addEventListener("touchmove", moveTouch);
  document.addEventListener("pointermove", move);
  document.addEventListener("pointerup", stop);
});
welcome.addEventListener("click", async () => {
  // Either do the navbar animation, or show a fake calculator
  if (Math.random() < 0.5) {
    document.getElementById("welcome").classList.add("loading");
    if (!fakeCalc.classList.contains("hidden")) {
      // If already visible, re-open
      fakeCalc.classList.add("hidden");
      fakeCalc.offsetWidth;
    }
    setTimeout(() => {
      fakeCalc.classList.remove("hidden");
    }, 200);
    setTimeout(() => {
      document.getElementById("welcome").classList.remove("loading");
    }, 500);
  } else {
    if (timeout) clearTimeout(timeout);
    nav.classList.remove("welcome-animation");
    nav.offsetWidth;
    nav.classList.add("welcome-animation");
    timeout = setTimeout(() => {
      nav.classList.remove("welcome-animation");
    }, 1000);
  }
});

// Particles.js in background
(async () => {
  await loadSlim(tsParticles);
  await tsParticles.load({
    id: "tsparticles",
    options: {
      "particles": {
        "number": {
          "value": 80,
          "density": {
            "enable": true,
            "width": 800
          }
        },
        "color": {
          "value": "#bde4ff"
        },
        "shape": {
          "type": "circle"
        },
        "opacity": {
          "value": 0.5
        },
        "size": {
          "value": {
            "min": 0,
            "max": 3
          }
        },
        "links": {
          "enable": true,
          "distance": 150,
          "color": "#3498db",
          "opacity": 0.6,
          "width": 1
        },
        "move": {
          "enable": true,
          "speed": 1,
          "direction": "none",
          "random": false,
          "straight": false,
          "outModes": {
            "default": "out"
          }
        }
      },
      "interactivity": {
        "detectsOn": "window",
        "events": {
          "onHover": {
            "enable": true,
            "mode": "grab"
          },
          "onClick": {
            "enable": true,
            "mode": "push"
          }
        },
        "modes": {
          "grab": {
            "distance": 100,
            "links": {
              "opacity": 0.5
            }
          },
          "push": {
            "quantity": 3
          }
        }
      },
      "detectRetina": true
    }
  });
})();
