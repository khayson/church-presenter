// Turns the microphone into short WAV recordings, one per spoken phrase, for the speech engine.
export const RATE = 16000 // samples per second; what Whisper wants
export const BLOCK = RATE / 10 // a tenth of a second

// How loud a block is: 0 = silence, about 0.1 = ordinary speech.
export const loudness = (block: Float32Array) => Math.sqrt(block.reduce((sum, s) => sum + s * s, 0) / block.length)

// Collects blocks and gives a phrase back when the speaker pauses.
export class Phrases {
  private blocks: Float32Array[] = []
  private levels: number[] = []
  private quiet = 0 // blocks since the last loud one

  push(block: Float32Array): Float32Array | null {
    const level = loudness(block)
    // Compared with the loudest part of this phrase, so it works in a noisy hall as well as a quiet office.
    const loud = level > Math.max(0.004, 0.12 * Math.max(0, ...this.levels))
    this.blocks.push(block)
    this.levels.push(level)
    this.quiet = loud ? 0 : this.quiet + 1
    if (this.quiet === this.blocks.length) {
      // Nobody has spoken yet: keep only the last moment, so the first word isn't clipped.
      this.blocks = this.blocks.slice(-3)
      this.levels = this.levels.slice(-3)
      this.quiet = this.blocks.length
      return null
    }
    if (this.quiet >= 6) return this.take(this.blocks.length)
    if (this.blocks.length < 100) return null
    // Ten seconds without a pause: cut at the quietest moment of the last three, which is most likely between words.
    const last = this.levels.slice(-30)
    return this.take(this.levels.length - 30 + last.indexOf(Math.min(...last)) + 1)
  }

  // The phrase that is still being spoken, or null in silence.
  soFar = () => (this.quiet < this.blocks.length ? join(this.blocks) : null)

  private take(count: number): Float32Array {
    const taken = this.blocks.splice(0, count)
    this.levels.splice(0, count)
    this.quiet = Math.min(this.quiet, this.blocks.length)
    return join(taken)
  }
}

function join(blocks: Float32Array[]): Float32Array {
  const all = new Float32Array(blocks.length * BLOCK)
  blocks.forEach((b, i) => all.set(b, i * BLOCK))
  return all
}

// Short sentences read as one paragraph. A verse ends it, because it stands right under the words that named it.
export function paragraphs<T>(lines: { text: string; heard: T[] }[]): { text: string; heard: T[] }[] {
  const all: { text: string; heard: T[] }[] = []
  for (const line of lines) {
    const last = all.at(-1)
    if (last && !last.heard.length && last.text.length < 140) all[all.length - 1] = { text: `${last.text} ${line.text}`, heard: line.heard }
    else all.push(line)
  }
  return all
}

export type Found = { title: string; quoted: boolean; whole: boolean }

// Automatic projection: decides which passage, if any, goes on the screen next.
// Halfway through a phrase "John 3:1" may still become "John 3:16", so a passage has to be heard the same way twice,
// or be in the finished phrase.
export class Auto {
  private before = '' // the candidate in the previous look at this phrase
  private done = new Set<string>() // already projected during this phrase
  private last = '' // the last one projected at all

  next<T extends Found>(found: T[], finished: boolean): T | null {
    // A chapter alone waits for its verse. Of several passages the newest counts.
    const candidate = found.findLast((f) => !f.whole)
    const sure = !!candidate && (finished || candidate.title === this.before)
    this.before = candidate?.title ?? ''
    // Reading on in the same verse must not bring back what the operator cleared; naming it again does.
    const project = sure && !this.done.has(candidate.title) && !(candidate.quoted && candidate.title === this.last)
    if (project) {
      this.done.add(candidate.title)
      this.last = candidate.title
    }
    if (finished) {
      this.before = ''
      this.done.clear()
    }
    return project ? candidate : null
  }
}

// A WAV file: 16-bit, one channel.
export function wav(samples: Float32Array): Uint8Array {
  const file = new DataView(new ArrayBuffer(44 + samples.length * 2))
  const text = (at: number, s: string) => [...s].forEach((c, i) => file.setUint8(at + i, c.charCodeAt(0)))
  text(0, 'RIFF'); file.setUint32(4, 36 + samples.length * 2, true); text(8, 'WAVEfmt ')
  file.setUint32(16, 16, true); file.setUint16(20, 1, true); file.setUint16(22, 1, true)
  file.setUint32(24, RATE, true); file.setUint32(28, RATE * 2, true); file.setUint16(32, 2, true); file.setUint16(34, 16, true)
  text(36, 'data'); file.setUint32(40, samples.length * 2, true)
  samples.forEach((s, i) => file.setInt16(44 + i * 2, Math.max(-1, Math.min(1, s)) * 32767, true))
  return new Uint8Array(file.buffer)
}

// Runs on the browser's audio thread and passes the sound on in blocks.
const WORKLET = `registerProcessor('blocks', class extends AudioWorkletProcessor {
  block = new Float32Array(${BLOCK}); at = 0
  process([[channel]]) {
    for (const s of channel ?? []) {
      this.block[this.at++] = s
      if (this.at === ${BLOCK}) { this.port.postMessage(this.block); this.block = new Float32Array(${BLOCK}); this.at = 0 }
    }
    return true
  }
})`

// Opens the microphone. onblock gets the sound; onlost is called if the microphone is unplugged.
export async function openMicrophone(id: string, onblock: (b: Float32Array) => void, onlost: () => void) {
  // The browser's call filters are off: they are made for one voice near a laptop, and damage sound from a mixer.
  const stream = await navigator.mediaDevices.getUserMedia({
    audio: { deviceId: id ? { ideal: id } : undefined, echoCancellation: false, noiseSuppression: false, autoGainControl: true },
  })
  const context = new AudioContext({ sampleRate: RATE })
  const close = () => {
    stream.getTracks().forEach((t) => t.stop())
    context.close()
  }
  try {
    const url = URL.createObjectURL(new Blob([WORKLET], { type: 'text/javascript' }))
    await context.audioWorklet.addModule(url)
    URL.revokeObjectURL(url)
    const node = new AudioWorkletNode(context, 'blocks', { numberOfOutputs: 0, channelCount: 1, channelCountMode: 'explicit' })
    node.port.onmessage = (e) => onblock(e.data)
    context.createMediaStreamSource(stream).connect(node)
  } catch (e) {
    close()
    throw e
  }
  stream.getAudioTracks()[0].onended = onlost
  return close
}
