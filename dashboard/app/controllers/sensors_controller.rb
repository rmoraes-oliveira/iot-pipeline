class SensorsController < ApplicationController
  def index
    @collectors = InfluxService.get_collectors(params[:client_id], params[:range] || "-1h", 500)
    @by_measurement = @collectors.group_by(&:measurement).transform_values do |records|
      records.group_by(&:client_id).map do |client_id, r|
        { name: client_id, data: r.map { |c| [c.time, c.value] } }
      end
    end
  end
end
