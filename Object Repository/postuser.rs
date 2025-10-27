<?xml version="1.0" encoding="UTF-8"?>
<WebServiceRequestEntity>
   <description></description>
   <name>postuser</name>
   <tag></tag>
   <elementGuidId>b11c8281-2e84-4e8a-88df-eed71973236e</elementGuidId>
   <selectorMethod>BASIC</selectorMethod>
   <smartLocatorEnabled>false</smartLocatorEnabled>
   <useRalativeImagePath>false</useRalativeImagePath>
   <authorizationRequest>
      <authorizationInfo>
         <entry>
            <key>bearerToken</key>
            <value>sb_secret_VMbVohxbtlp7c4H4xzd7UQ_CGP_TGVv</value>
         </entry>
      </authorizationInfo>
      <authorizationType>Bearer</authorizationType>
   </authorizationRequest>
   <autoUpdateContent>false</autoUpdateContent>
   <connectionTimeout>0</connectionTimeout>
   <followRedirects>true</followRedirects>
   <httpBody></httpBody>
   <httpBodyContent>{
  &quot;text&quot;: &quot;{\n  \&quot;first_name\&quot;: \&quot;${firstName}\&quot;,\n  \&quot;last_name\&quot;: \&quot;${lastName}\&quot;,\n  \&quot;username\&quot;: \&quot;${userName}\&quot;,\n  \&quot;job_position\&quot;: \&quot;${jobPosition}\&quot;,\n  \&quot;job_level\&quot;: \&quot;${joblevel}\&quot;,\n  \&quot;salary\&quot;: 8000000,\n  \&quot;work_duration\&quot;: 2\n}&quot;,
  &quot;contentType&quot;: &quot;application/json&quot;,
  &quot;charset&quot;: &quot;UTF-8&quot;
}</httpBodyContent>
   <httpBodyType>text</httpBodyType>
   <httpHeaderProperties>
      <isSelected>true</isSelected>
      <matchCondition>equals</matchCondition>
      <name>apikey</name>
      <type>Main</type>
      <value>${GlobalVariable.APIKEY}</value>
      <webElementGuid>9abc5678-5e63-43bb-be03-a499028e4633</webElementGuid>
   </httpHeaderProperties>
   <httpHeaderProperties>
      <isSelected>true</isSelected>
      <matchCondition>equals</matchCondition>
      <name>Authorization</name>
      <type>Main</type>
      <value>${GlobalVariable.AUTH}</value>
      <webElementGuid>df728eb5-5cff-437b-b3c8-d47c98bca0e4</webElementGuid>
   </httpHeaderProperties>
   <httpHeaderProperties>
      <isSelected>true</isSelected>
      <matchCondition>equals</matchCondition>
      <name>Content-Type</name>
      <type>Main</type>
      <value>application/json</value>
      <webElementGuid>039d8ab2-0ebc-40e0-ae52-3649ab7fb993</webElementGuid>
   </httpHeaderProperties>
   <katalonVersion>10.3.1</katalonVersion>
   <maxResponseSize>0</maxResponseSize>
   <migratedVersion>5.4.1</migratedVersion>
   <path></path>
   <restRequestMethod>POST</restRequestMethod>
   <restUrl>${GlobalVariable.BASE_URL}</restUrl>
   <serviceType>RESTful</serviceType>
   <soapBody></soapBody>
   <soapHeader></soapHeader>
   <soapRequestMethod></soapRequestMethod>
   <soapServiceEndpoint></soapServiceEndpoint>
   <soapServiceFunction></soapServiceFunction>
   <socketTimeout>0</socketTimeout>
   <useServiceInfoFromWsdl>true</useServiceInfoFromWsdl>
   <variables>
      <defaultValue>'coba'</defaultValue>
      <description></description>
      <id>6b1b37bf-6962-4b23-b56e-84b5dfc5eb8b</id>
      <masked>false</masked>
      <name>firstName</name>
   </variables>
   <variables>
      <defaultValue>'okey'</defaultValue>
      <description></description>
      <id>37bbb7c4-29fb-4832-9988-9cfdf5c53158</id>
      <masked>false</masked>
      <name>lastName</name>
   </variables>
   <variables>
      <defaultValue>'aja'</defaultValue>
      <description></description>
      <id>159ed411-d79f-4b44-b33c-cd736bb577c9</id>
      <masked>false</masked>
      <name>userName</name>
   </variables>
   <variables>
      <defaultValue>'ceo'</defaultValue>
      <description></description>
      <id>82f1fa5b-951a-4a8d-b03a-661b3c4a3ace</id>
      <masked>false</masked>
      <name>jobPosition</name>
   </variables>
   <variables>
      <defaultValue>'boss'</defaultValue>
      <description></description>
      <id>aac22fab-b5f7-4d86-bb8e-61b38e17c867</id>
      <masked>false</masked>
      <name>joblevel</name>
   </variables>
   <verificationScript>import static org.assertj.core.api.Assertions.*

import com.kms.katalon.core.testobject.RequestObject
import com.kms.katalon.core.testobject.ResponseObject
import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import com.kms.katalon.core.webservice.verification.WSResponseManager

import groovy.json.JsonSlurper
import internal.GlobalVariable as GlobalVariable

RequestObject request = WSResponseManager.getInstance().getCurrentRequest()

ResponseObject response = WSResponseManager.getInstance().getCurrentResponse()


WS.verifyResponseStatusCode(response, 201)

assertThat(response.getStatusCode()).isEqualTo(201)



</verificationScript>
   <wsdlAddress></wsdlAddress>
</WebServiceRequestEntity>
