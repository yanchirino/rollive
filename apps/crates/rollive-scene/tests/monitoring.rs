use rollive_scene::Monitoring;

#[test]
fn monitoring_routes_to_monitor_and_output() {
    assert!(!Monitoring::Off.monitored() && Monitoring::Off.in_output());
    assert!(Monitoring::MonitorOnly.monitored() && !Monitoring::MonitorOnly.in_output());
    assert!(Monitoring::MonitorAndOutput.monitored() && Monitoring::MonitorAndOutput.in_output());
}
