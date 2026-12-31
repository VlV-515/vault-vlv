import { mount } from 'svelte';
import './app.css';
import App from './App.svelte';
import Quick from './components/Quick.svelte';

const quick = location.search.startsWith('?quick');
document.documentElement.classList.toggle('quick', quick);

export default mount(quick ? Quick : App, { target: document.getElementById('app')! });
