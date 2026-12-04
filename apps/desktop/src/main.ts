import './shared/ui/base.css';
import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';
import { mount } from 'svelte';
import App from './App.svelte';
import { isProjectorWindow } from './features/projector/isProjectorWindow';
import { watchProjectorClicks } from './features/projector/watchProjectorClicks';

const target = document.getElementById('app');
if (!target) throw new Error('#app root missing');
// Projector windows show only the native picture painted beneath their transparent page.
if (isProjectorWindow(getCurrentWebviewWindow().label)) watchProjectorClicks(window);
else mount(App, { target });
