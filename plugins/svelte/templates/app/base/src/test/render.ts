import { mount, tick, unmount } from 'svelte';
import type { Component } from 'svelte';

type Mounted = ReturnType<typeof mount>;
const mounted: { instance: Mounted; target: HTMLElement }[] = [];

/** Mounts a Svelte component into the jsdom document and returns its container. */
export function render<Props extends Record<string, unknown>>(
  component: Component<Props>,
  props: Props,
): HTMLElement {
  const target = document.body.appendChild(document.createElement('div'));
  mounted.push({ instance: mount(component, { target, props }), target });
  return target;
}

export function unmountAll(): void {
  for (const { instance, target } of mounted.splice(0)) {
    void unmount(instance);
    target.remove();
  }
}

/** Sets an input value the way a user would and lets Svelte update. */
export async function type(input: HTMLInputElement, value: string): Promise<void> {
  input.value = value;
  input.dispatchEvent(new Event('input', { bubbles: true }));
  await tick();
}

export { tick };
