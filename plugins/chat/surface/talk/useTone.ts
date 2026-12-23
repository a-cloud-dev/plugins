import { useEffect } from 'react'

const EVERY_MS = 3000
const TONES = [659, 523]
const LENGTH = 0.35
const LOUDNESS = 0.12

function chime(audio: AudioContext) {
  TONES.forEach((pitch, at) => {
    const start = audio.currentTime + at * LENGTH
    const tone = audio.createOscillator()
    const volume = audio.createGain()
    tone.frequency.value = pitch
    volume.gain.setValueAtTime(0, start)
    volume.gain.linearRampToValueAtTime(LOUDNESS, start + 0.02)
    volume.gain.exponentialRampToValueAtTime(0.001, start + LENGTH)
    tone.connect(volume).connect(audio.destination)
    tone.start(start)
    tone.stop(start + LENGTH)
  })
}

export function useTone(isOn: boolean) {
  useEffect(() => {
    if (!isOn) return
    const audio = new AudioContext()
    const play = () => (audio.state === 'running' ? chime(audio) : undefined)
    audio.resume().then(play, () => undefined)
    const timer = setInterval(play, EVERY_MS)
    return () => {
      clearInterval(timer)
      void audio.close()
    }
  }, [isOn])
}
