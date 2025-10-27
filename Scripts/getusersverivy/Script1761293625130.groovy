import static com.kms.katalon.core.testobject.ObjectRepository.findTestObject
import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import internal.GlobalVariable as GlobalVariable

// Send GET request
def response = WS.sendRequest(findTestObject('katalon GET User', [('variable') : GlobalVariable.BASE_URL]))

// Verify HTTP response status
WS.verifyResponseStatusCode(response, 200)

// Verify response fields
WS.verifyElementPropertyValue(response, '[0].id', 544)

WS.verifyElementPropertyValue(response, '[0].first_name', 'Manusia')

WS.verifyElementPropertyValue(response, '[0].last_name', 'Super')

WS.verifyElementPropertyValue(response, '[0].username', 'user_544')

WS.verifyElementPropertyValue(response, '[0].job_position', 'QA Engineer')

WS.verifyElementPropertyValue(response, '[0].job_level', 'Manager')

WS.verifyElementPropertyValue(response, '[0].salary', 999999999999)

WS.verifyElementPropertyValue(response, '[0].work_duration', 30)

