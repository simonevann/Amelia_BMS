# Project Configuration

This directory contains the default project structure from which Amelia_BMS will load its configuration and build its internal information model.

The files and directories provided here contain dummy data intended for development, testing and demonstration purposes.

The project structure is designed to define:

- Physical and logical plant hierarchy.
- Entities and their associated data points.
- MQTT subscriptions and technical metadata.
- Entity properties and MQTT data mappings.
- Alarm definitions and conditions.

The configuration is based on human-readable TOML and CSV files, following the file-based architecture of Amelia_BMS.

The filesystem represents the project hierarchy, while Amelia_BMS loads and translates this structure into its internal runtime model.

## Usage

This directory can be used as a reference template when creating a new Amelia_BMS project. The example configuration and dummy data should be replaced with the actual plant structure, entities and MQTT data points.

## Development Notice

The current project structure is preliminary and may evolve during the development of Amelia_BMS.

The provided data does not represent a real installation and is not intended for production use.
