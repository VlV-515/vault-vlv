import { mount } from 'svelte';
import './app.css';
import App from './App.svelte';
import Quick from './components/Quick.svelte';
import { onCopy } from './lib/clipboard';

const quick = location.search.startsWith('?quick');
document.documentElement.classList.toggle('quick', quick);

document.addEventListener('copy', onCopy);
document.addEventListener('cut', onCopy);

export default mount(quick ? Quick : App, { target: document.getElementById('app')! });
