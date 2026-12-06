package dev.ppcube.client;

import java.util.Collections;
import java.util.List;

/** One business metric of a release. */
public final class MetricSummary {
  private final String id;
  private final int version;
  private final String name;
  private final String unit;
  private final List<String> implementations;

  MetricSummary(dev.ppcube.metric.v1.MetricSummary summary) {
    this.id = summary.getId();
    this.version = summary.getVersion();
    this.name = summary.getName();
    this.unit = summary.hasUnit() ? summary.getUnit() : null;
    this.implementations = Collections.unmodifiableList(summary.getImplementationsList());
  }

  public String id() {
    return id;
  }

  public int version() {
    return version;
  }

  public String name() {
    return name;
  }

  /** The unit, or {@code null} when the metric states none. */
  public String unit() {
    return unit;
  }

  /** The technical metrics that implement it, the first to be tried first. */
  public List<String> implementations() {
    return implementations;
  }
}
