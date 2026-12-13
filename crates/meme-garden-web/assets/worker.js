import init, { Microscope } from '../meme-garden-web.js';

const ready = init();
let scope;
self.onmessage = async ({ data }) => {
  try {
    await ready;
    switch (data.command) {
      case 'new':
        scope?.free();
        scope = new Microscope(data.preset, data.seed);
        break;
      case 'step': scope.step(data.value); break;
      case 'seek': scope.seek(data.value); break;
      case 'fork': scope.fork(data.value); break;
      case 'tree': return postMessage({ tree: JSON.parse(scope.tree(data.value)) });
      case 'story': return postMessage({ ...data, events: JSON.parse(scope.story(data.world === 'alternate', data.id)) });
    }
    postMessage({ frame: JSON.parse(scope.frame()) });
  } catch (error) {
    postMessage({ error: String(error) });
  }
};
