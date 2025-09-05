use std::collections::HashMap;
use std::io;
use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use hound;
use samplerate::{convert, ConverterType};

type Sample = Vec<f32>;
type Track = usize;

pub struct CpalPlayer {
    sample_rate: u32,
    stream: cpal::Stream,
    volume: Arc<Mutex<f32>>,
    sounds: Arc<Mutex<HashMap<Track, Sample>>>,
    current_track: Arc<Mutex<Option<Track>>>,
    current_position: Arc<Mutex<usize>>,
}

impl CpalPlayer {
    pub fn new(volume: f32) -> Self {
        let volume = Arc::new(Mutex::new(volume));
        let current_track = Arc::new(Mutex::new(None));
        let current_position = Arc::new(Mutex::new(0));
        let host = cpal::default_host();
        let device = host.default_output_device().expect("No output device");
        let config = device.default_output_config().unwrap();
        let sounds = Arc::new(Mutex::new(HashMap::new()));
        let sample_rate = config.sample_rate().0;
        let stream = Self::create_stream(
            &device,
            &config.into(),
            Arc::clone(&sounds),
            Arc::clone(&volume),
            Arc::clone(&current_track),
            Arc::clone(&current_position),
        );
        Self {
            sample_rate,
            stream,
            volume,
            sounds,
            current_track,
            current_position,
        }
    }
    pub fn add<R: io::Read>(&mut self, track: Track, reader: R) {
        let reader = hound::WavReader::new(reader).expect("Failed to open WAV file");
        let spec = reader.spec();
        let samples: Vec<f32> = reader
            .into_samples::<i16>()
            .map(|s| s.unwrap() as f32 / i8::MAX as f32)
            .collect();
        let resampled = convert(
            spec.sample_rate,
            self.sample_rate,
            spec.channels as usize,
            ConverterType::Linear,
            &samples,
        )
        .expect("Failed to resample sound");
        self.sounds.lock().unwrap().insert(track, resampled);
    }

    pub fn play(&mut self, track: Track) {
        self.stream.play().expect("Failed to play stream");
        if *self.current_track.lock().unwrap() != Some(track) {
            *self.current_track.lock().unwrap() = Some(track);
            *self.current_position.lock().unwrap() = 0;
        }
    }

    pub fn stop(&mut self) {
        self.stream.pause().expect("Failed to pause stream");
    }

    pub fn rewind(&mut self) {
        *self.current_position.lock().unwrap() = 0;
    }

    pub fn set_volume(&mut self, volume: f32) {
        *self.volume.lock().unwrap() = volume;
    }

    pub fn volume(&self) -> f32 {
        *self.volume.lock().unwrap()
    }

    fn create_stream(
        device: &cpal::Device,
        config: &cpal::StreamConfig,
        sounds: Arc<Mutex<HashMap<Track, Sample>>>,
        volume: Arc<Mutex<f32>>,
        current_track: Arc<Mutex<Option<Track>>>,
        current_position: Arc<Mutex<usize>>,
    ) -> cpal::Stream {
        let stream = device
            .build_output_stream(
                &config,
                move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                    let current_track = *current_track.lock().unwrap();
                    let track: Option<Vec<f32>> =
                        current_track.map(|i| sounds.lock().unwrap()[&i].clone());
                    let mut current_position = current_position.lock().unwrap();
                    for sample in data.iter_mut() {
                        if let Some(track) = &track {
                            if *current_position < track.len() {
                                *sample = track[*current_position] * *volume.lock().unwrap();
                                *current_position += 1;
                                continue;
                            }
                        }
                        *sample = 0.0;
                    }
                },
                move |err| panic!("Stream error: {}", err),
                None,
            )
            .expect("Failed to build stream");
        stream.pause().expect("Failed to pause the stream");
        return stream;
    }
}
