class InfluxService
  def self.client
    @client ||= InfluxDB2::Client.new(
      ENV.fetch('INFLUX_URL'),
      ENV.fetch('INFLUX_TOKEN'),
      bucket: ENV.fetch('INFLUX_BUCKET'),
      org: ENV.fetch('INFLUX_ORG'),
      use_ssl: false
    )
  end

  WINDOW_BY_RANGE = {
    "-15m" => "1m",
    "-1h"  => "5m",
    "-6h"  => "15m",
    "-24h" => "1h"
  }.freeze

  def self.get_collectors(client_id = nil, range = "-1h", limit = 100)
    query_api = client.create_query_api
    window = WINDOW_BY_RANGE.fetch(range, "5m")

    query = <<~QUERY
      from(bucket: "#{ENV.fetch('INFLUX_BUCKET')}")
        |> range(start: #{range})
        |> filter(fn: (r) => r._measurement == "sensor-reading")
        #{client_id ? "|> filter(fn: (r) => r.client_id == \"#{client_id}\")" : ""}
        |> aggregateWindow(every: #{window}, fn: mean, createEmpty: false)
        |> pivot(rowKey:["_time"], columnKey: ["_field"], valueColumn: "_value")
        |> keep(columns: ["_time", "client_id", "measurement", "value"])
        |> sort(columns: ["_time"], desc: false)
    QUERY

    result = query_api.query(query: query)

    collectors = []

    result.each do |table|
      table.records.each do |record|
        time = record.values["_time"]
        client_id = record.values["client_id"]
        measurement = record.values["measurement"]
        collector = Collector.new(
          id: "#{client_id}-#{measurement}-#{time}",
          time: Time.parse(time),
          client_id: client_id,
          measurement: measurement,
          value: record.values["value"]
        )
        collectors << collector
      end
    end

    collectors
  end
end