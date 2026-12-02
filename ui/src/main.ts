import { mount } from 'svelte';
import '@fontsource/pixelify-sans/400.css';
import '@fontsource/pixelify-sans/600.css';
import { getCurrentWindow } from '@tauri-apps/api/window';
import App from './App.svelte';
import TaskPanel from './TaskPanel.svelte';
import './app.css';

// Both windows load this page: `tasks` is the task panel, `mascot` the duck.
const Root = getCurrentWindow().label === 'tasks' ? TaskPanel : App;

export default mount(Root, { target: document.getElementById('app')! });
