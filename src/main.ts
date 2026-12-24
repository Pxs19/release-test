import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

const browseButton =
  document.querySelector<HTMLButtonElement>("#browse-button")!;

const installButton =
  document.querySelector<HTMLButtonElement>("#install-button")!;

const installPath = document.querySelector<HTMLInputElement>("#install-path")!;

const status = document.querySelector<HTMLParagraphElement>("#status")!;

const log = document.querySelector<HTMLPreElement>("#log")!;

// Browse folder
browseButton.addEventListener("click", async () => {
  try {
    const selected = await open({
      directory: true,
      multiple: false,
      title: "Choose installation location",
    });

    if (typeof selected === "string") {
      installPath.value = selected;
      installButton.disabled = false;
      status.textContent = "Installation location selected";
      log.textContent = selected;
    }
  } catch (error) {
    status.textContent = "Failed to open folder picker";
    log.textContent = String(error);
  }
});

// Install Discord Phoenix
installButton.addEventListener("click", async () => {
  const parentPath = installPath.value.trim();

  if (!parentPath) {
    status.textContent = "Please choose an installation location";
    return;
  }

  installButton.disabled = true;
  browseButton.disabled = true;

  status.textContent = "Installing Discord Phoenix...";
  log.textContent = "Starting patcher...\n";

  try {
    const result = await invoke<string>("install_discord", {
      parentPath,
    });

    status.textContent = "Installation completed!";
    log.textContent += `\n${result}`;
  } catch (error) {
    status.textContent = "Installation failed";
    log.textContent += `\nError:\n${String(error)}`;
  } finally {
    installButton.disabled = false;
    browseButton.disabled = false;
  }
});
