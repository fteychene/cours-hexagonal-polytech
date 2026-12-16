import { app } from './app.js'
import { Concert } from './models/concert.model.js'

if (!Concert.findById('c1')) {
  Concert.create({ id: 'c1', name: 'Concert de démo', capacity: { fosse: 100, gradin: 50 }, basePriceCents: 4500 })
}

const port = Number(process.env.PORT ?? 3000)
app.listen(port, () => console.log(`Billetterie (couches) sur http://localhost:${port}`))
