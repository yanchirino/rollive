use rollive_output::OutputRequest;
use rollive_setup::{Destination, OutputCanvas, Setup};
use uuid::Uuid;

use super::target::Target;
use super::targets::stream_targets;
use crate::encoding::{stream_request, vertical_request};

/// One canvas on its way to the destinations that stream it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamOutput {
    pub canvas: OutputCanvas,
    pub request: OutputRequest,
    pub targets: Vec<Target>,
}

/// The streamed destinations split by the canvas each one gets; a canvas nobody streams is left
/// out.
pub fn stream_outputs(
    setup: &Setup,
    streamed: &[Destination],
    secret_of: impl Fn(Uuid) -> String,
) -> Vec<StreamOutput> {
    [OutputCanvas::Main, OutputCanvas::Vertical]
        .into_iter()
        .filter_map(|canvas| {
            let own: Vec<Destination> = streamed
                .iter()
                .filter(|d| setup.canvas_of(d.id) == canvas)
                .cloned()
                .collect();
            let request = stream_request(setup, &own);
            (!own.is_empty()).then(|| StreamOutput {
                canvas,
                request: match canvas {
                    OutputCanvas::Main => request,
                    OutputCanvas::Vertical => vertical_request(setup, request),
                },
                targets: stream_targets(setup, &own, &secret_of),
            })
        })
        .collect()
}
