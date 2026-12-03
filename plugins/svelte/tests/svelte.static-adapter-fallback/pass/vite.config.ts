import adapter from '@sveltejs/adapter-static';
export default { plugins: [sveltekit({ adapter: adapter({ fallback: 'index.html' }) })] };
