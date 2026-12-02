import { mount } from 'svelte';
import '@fontsource/pixelify-sans/400.css';
import '@fontsource/pixelify-sans/600.css';
import { getCurrentWindow } from '@tauri-apps/api/window';
import App from './App.svelte';
import TaskPanel from './TaskPanel.svelte';
import * as api from './lib/api';
import { setLang } from './lib/i18n.svelte';
import './app.css';

// Both windows load this page: `tasks` is the task panel, `mascot` the duck.
const Root = getCurrentWindow().label === 'tasks' ? TaskPanel : App;

// Both follow the language picked on the settings page.
api.onSettingsChanged((settings) => setLang(settings.language));

// Mount once the language is known, so the page never shows in the wrong one.
api
  .getSettings()
  .then((settings) => setLang(settings.language))
  .catch(console.error)
  .finally(() => mount(Root, { target: document.getElementById('app')! }));
