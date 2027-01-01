import '@fontsource/saira-semi-condensed/latin-500.css'
import '@fontsource/saira-semi-condensed/latin-700.css'
import { createRoot } from 'react-dom/client'
import { App } from './App'
import './styles.css'

if (!import.meta.env.DEV) addEventListener('contextmenu', (e) => { if (!(e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement)) e.preventDefault() })
createRoot(document.getElementById('root')!).render(<App />)
