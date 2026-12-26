import { EventEmitter } from 'events';

export async function runTask(emitter) {
  try {
    const value = await Promise.resolve('ok');
    emitter.emit('done', value);
    return value;
  } catch (err) {
    throw new Error('task failed');
  }
}

export function createEmitter() {
  const em = new EventEmitter();
  em.on('done', () => {});
  return em;
}
