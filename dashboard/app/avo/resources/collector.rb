class Avo::Resources::Collector < Avo::BaseResource
  self.model_class = Collector
  self.title = :id
  self.includes = []
  self.find_record_method = -> { model_class.find(id) }
  self.index_query = -> { model_class.all }

  def fields
    field :client_id, as: :text, sortable: false
    field :measurement, as: :text, sortable: false
    field :value, as: :number, sortable: false
    field :time, as: :text, sortable: false
  end
end
