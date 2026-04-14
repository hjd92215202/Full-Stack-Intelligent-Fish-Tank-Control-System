import axios from 'axios'

const API_BASE = '/api'

const client = axios.create({
  baseURL: API_BASE,
  timeout: 5000
})

export const fetchState = () => {
  return client.get('/state')
}

export const sendCommand = (action, token) => {
  return client.post('/command', { action, token })
}

export const healthCheck = () => {
  return client.get('/health')
}
