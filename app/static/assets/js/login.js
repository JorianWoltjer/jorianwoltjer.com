const form = document.getElementById("login-form");
const alertElem = document.getElementById("alert");
const button = form.querySelector("button[type=submit]");
const turnstileWidget = document.getElementById("login-turnstile");
let submitting = false;
let turnstileToken = null;

function setTurnstileToken(token) {
  turnstileToken = token;
  button.disabled = submitting || Boolean(turnstileWidget && !token);
}

function clearTurnstileToken() {
  setTurnstileToken(null);
}

form.addEventListener("submit", async (e) => {
  e.preventDefault();
  if (button.disabled) return;
  alertElem.textContent = "";
  submitting = true;
  button.disabled = true;
  button.textContent = "Submitting...";
  try {
    const res = await fetch(form.action, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
      },
      body: JSON.stringify({
        password: form.password.value.trim(),
        "cf-turnstile-response": turnstileToken,
      }),
    });
    if (res.ok) {
      const back = new URLSearchParams(window.location.search).get("back");
      if (back && /^\/[a-z]/.test(back)) {
        // If there is a back URL, redirect to it
        document.location.href = back;
      } else if ("navigation" in window && navigation.canGoBack) {
        navigation.back();
      } else {
        document.location.href = "/blog";
      }
    } else {
      alertElem.textContent =
        res.status === 401 ? "Invalid password" :
          res.status === 403 ? "Security check failed. Please try again." :
            "Login is temporarily unavailable. Please try again.";
    }
  } catch {
    alertElem.textContent = "Could not reach the server. Please try again.";
  } finally {
    submitting = false;
    clearTurnstileToken();
    button.textContent = "Submit";
    // Tokens are single-use, including when the password was incorrect
    if (turnstileWidget) window.turnstile?.reset(turnstileWidget);
  }
});
