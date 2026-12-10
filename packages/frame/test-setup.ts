// bunfig.toml `[test] preload`: happy-dom globals (window / document / Element.animate / matchMedia) を登録
import { GlobalRegistrator } from '@happy-dom/global-registrator'

GlobalRegistrator.register()
