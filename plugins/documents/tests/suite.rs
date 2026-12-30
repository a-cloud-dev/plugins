mod suite {
    #[cfg(feature = "assistants")]
    mod assistant;
    mod filing;
    mod formats;
    mod inbox;
    mod kept;
    mod order;
    mod privacy;
    #[cfg(feature = "programs")]
    mod programs;
    mod queue;
    mod shelf;
    mod sources;
    mod world;
}
