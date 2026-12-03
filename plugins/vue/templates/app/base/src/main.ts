import { createApp } from 'vue';

import App from './app/App.vue';
import { createAppRouter } from './app/router';
import './styles.css';

createApp(App).use(createAppRouter()).mount('#app');
