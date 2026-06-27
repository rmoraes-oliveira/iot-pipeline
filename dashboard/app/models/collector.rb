class Collector
  include ActiveModel::Model
  include ActiveModel::Conversion

  attr_accessor :id, :time, :client_id, :measurement, :value

  def persisted?
    true
  end

  def self.all(range: "-1h", limit: 100)
    InfluxService.get_collectors(nil, range, limit)
  end

  def self.find(id)
    all.find { |c| c.id == id.to_s }
  end

  def self.column_names
    %w[id client_id measurement value time]
  end
end
