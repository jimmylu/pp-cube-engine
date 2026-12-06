package dev.ppcube.client;

import dev.ppcube.metric.v1.Answer;
import dev.ppcube.metric.v1.Cell;
import dev.ppcube.metric.v1.Row;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

/** The rows of a metric, named by what was asked for, and what they rest on. */
public final class MetricAnswer {
  /** What a column is to the caller. */
  public enum Kind {
    DIMENSION,
    /** The start of a span of the period, as {@code 2026-01-01T00:00:00}. */
    TIME,
    METRIC,
    /** A kind this client does not know. */
    UNKNOWN
  }

  /** One column: the id of a dimension or of the business metric, and its kind. */
  public static final class Column {
    private final String id;
    private final Kind kind;

    Column(String id, Kind kind) {
      this.id = id;
      this.kind = kind;
    }

    public String id() {
      return id;
    }

    public Kind kind() {
      return kind;
    }

    @Override
    public String toString() {
      return id + " (" + kind + ")";
    }
  }

  private final List<Column> columns;
  private final List<List<Object>> rows;
  private final String basisJson;

  MetricAnswer(Answer answer) {
    List<Column> columns = new ArrayList<>(answer.getColumnsCount());
    for (dev.ppcube.metric.v1.Column column : answer.getColumnsList()) {
      columns.add(new Column(column.getId(), kind(column.getKind())));
    }
    List<List<Object>> rows = new ArrayList<>(answer.getRowsCount());
    for (Row row : answer.getRowsList()) {
      List<Object> cells = new ArrayList<>(row.getCellsCount());
      for (Cell cell : row.getCellsList()) {
        cells.add(value(cell));
      }
      rows.add(Collections.unmodifiableList(cells));
    }
    this.columns = Collections.unmodifiableList(columns);
    this.rows = Collections.unmodifiableList(rows);
    this.basisJson = answer.getBasisJson();
  }

  private static Kind kind(dev.ppcube.metric.v1.ColumnKind kind) {
    switch (kind) {
      case COLUMN_KIND_DIMENSION:
        return Kind.DIMENSION;
      case COLUMN_KIND_TIME:
        return Kind.TIME;
      case COLUMN_KIND_METRIC:
        return Kind.METRIC;
      default:
        return Kind.UNKNOWN;
    }
  }

  private static Object value(Cell cell) {
    switch (cell.getValueCase()) {
      case TEXT:
        return cell.getText();
      case NUMBER:
        return cell.getNumber();
      case BOOLEAN:
        return cell.getBoolean();
      default:
        // No value: the engine had none for this cell.
        return null;
    }
  }

  /** The columns, in the order asked: dimensions, the time, the metric. */
  public List<Column> columns() {
    return columns;
  }

  /**
   * The rows, by time and then by the dimensions as asked. A cell is a {@code String}, a
   * {@code Double}, a {@code Boolean} or {@code null}; the metric is a {@code Double}.
   */
  public List<List<Object>> rows() {
    return rows;
  }

  /**
   * What the answer rests on, as JSON: the release with its digests, the metric and its version,
   * the implementation that answered and why it was chosen, the query, and the statement by
   * fingerprint. Keep it with a number that is shown or stored.
   */
  public String basisJson() {
    return basisJson;
  }
}
