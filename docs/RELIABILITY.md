# Reliability

> Reliability requirements, SLOs, and operational guidelines for bobotyping.

## SLOs

- **Startup Success**: > 99.9% success rate in initializing the window and animation engine.
- **Frame Rate**: Maintain stable 60 FPS for animations without stuttering.
- **Resource Usage**: CPU < 1% on idle, < 5% during active typing; RAM < 100MB.

## Error Budget

- **Crash Tolerance**: No more than 1 crash per 1000 hours of continuous run.
- **Asset Loading**: Silent fallback to a default sprite if a custom asset fails to load.

## Monitoring

- **Local Logs**: Store logs in a standard location (e.g., `~/.logs/bobotyping.log`) for troubleshooting.
- **Self-Healing**: Automatic restart attempt if the animation thread hangs.
