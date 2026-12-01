import { mount } from 'svelte';
import '@fontsource/pixelify-sans/400.css';
import '@fontsource/pixelify-sans/600.css';
import App from './App.svelte';
import './app.css';

export default mount(App, { target: document.getElementById('app')! });
